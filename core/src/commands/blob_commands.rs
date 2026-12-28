use std::path::PathBuf;

use bytes::Bytes;
use bytesize::ByteSize;
use cached::AsyncRedisCache;
use cached::macros::concurrent_cached;
use sha2::{Digest, Sha256};
use uucore::fsext::FsMeta;
use uuid::Uuid;

use crate::config::BLOB_CONFIG;
use crate::constants::CACHE_PREFIX_GET_BLOB_BY_ID;
use crate::enums::BlobFileType;
use crate::models::Blob;

use super::redis_cache_store;

fn get_available_blob_directory(required_space: ByteSize) -> std::io::Result<PathBuf> {
    BLOB_CONFIG
        .directories()
        .iter()
        .filter_map(|directory| {
            if std::fs::create_dir_all(directory).is_err() {
                return None;
            }

            let Ok(statfs) = uucore::fsext::statfs(directory.as_os_str()) else {
                return None;
            };

            let available_space = ByteSize(statfs.f_bavail * statfs.block_size() as u64);

            if available_space < required_space {
                return None;
            }

            Some((directory, available_space))
        })
        .max_by_key(|(_, byte_size)| *byte_size)
        .map(|(directory, _)| directory)
        .cloned()
        .ok_or_else(|| std::io::Error::other("Could not get blob directory"))
}

#[allow(dead_code)]
pub(crate) async fn delete_blob(blob: &Blob<'_>) -> sqlx::Result<()> {
    let db_pool = crate::db_pool().await;

    sqlx::query!(
        r#"DELETE FROM blobs WHERE id = $1"#,
        blob.id, // $1
    )
    .execute(db_pool)
    .await?;

    let _ = std::fs::remove_file(blob.path());
    let _ = std::fs::remove_dir_all(blob.thumbnails_directory());

    Ok(())
}

#[concurrent_cached(
    map_error = r##"|_| sqlx::Error::RowNotFound"##,
    ty = "AsyncRedisCache<Uuid, Blob<'_>>",
    create = r##"{ redis_cache_store(CACHE_PREFIX_GET_BLOB_BY_ID).await }"##
)]
pub(crate) async fn get_blob_by_id<'a>(id: Uuid) -> sqlx::Result<Blob<'a>> {
    let db_pool = crate::db_pool().await;

    sqlx::query_as!(
        Blob,
        r#"SELECT id, directory, file_type  AS "file_type!: BlobFileType", size_bytes, sha256_checksum, created_at
        FROM blobs WHERE id = $1 LIMIT 1"#,
        id, // $1
    )
    .fetch_one(db_pool)
    .await
}

pub(crate) async fn get_or_insert_blob<'a>(content: &Bytes) -> sqlx::Result<Blob<'a>> {
    let mut hasher = Sha256::new();

    hasher.update(content);

    let hash_bytes = hasher.finalize();
    let sha256_checksum: String = hash_bytes.iter().map(|b| format!("{:02x}", b)).collect();
    let file_type = BlobFileType::try_from(content)?;
    let size_bytes = content.len() as i64;

    let db_pool = crate::db_pool().await;

    if let Ok(blob) = sqlx::query_as!(
        Blob,
        r#"SELECT id, directory, file_type  AS "file_type!: BlobFileType", size_bytes, sha256_checksum, created_at
        FROM blobs WHERE file_type = $1 AND size_bytes = $2 AND sha256_checksum = $3"#,
        file_type as _,  // $1
        size_bytes,      // $2
        sha256_checksum, // $3
    )
    .fetch_one(db_pool)
    .await
    {
        return Ok(blob);
    }

    let size = ByteSize(size_bytes as u64);

    if size > BLOB_CONFIG.max_size {
        return Err(sqlx::Error::Io(std::io::Error::other(
            "File size exceeds maximum allowed size".to_owned(),
        )));
    }

    let directory = get_available_blob_directory(size).map_err(sqlx::Error::Io)?;

    let mut transaction = db_pool.begin().await?;

    let blob = sqlx::query_as!(
        Blob,
        r#"INSERT INTO blobs (directory, file_type, size_bytes, sha256_checksum) VALUES ($1, $2, $3, $4)
        RETURNING id, directory, file_type AS "file_type!: BlobFileType", size_bytes, sha256_checksum, created_at"#,
        &directory.to_string_lossy(), // $1
        file_type as _,               // $2
        size_bytes,                   // $3
        sha256_checksum,              // $4
    )
    .fetch_one(&mut *transaction)
    .await?;

    std::fs::write(blob.path(), content)?;

    transaction.commit().await?;

    Ok(blob)
}

#[cfg(test)]
mod tests {
    use crate::test_utils::{fake_text_bytes, fake_uuid};

    use super::*;

    #[test]
    fn get_available_blob_directory_with_available_space_returns_path() {
        let result = get_available_blob_directory(ByteSize(0));

        assert!(result.is_ok());

        let directory = result.unwrap();

        assert!(BLOB_CONFIG.directories().contains(&directory));
    }

    #[test]
    fn get_available_blob_directory_with_insufficient_space_returns_err() {
        let result = get_available_blob_directory(ByteSize(u64::MAX));

        assert!(result.is_err());
        assert_eq!(result.unwrap_err().to_string(), "Could not get blob directory");
    }

    #[tokio::test]
    async fn get_blob_by_id_with_invalid_id_returns_err() {
        let result = get_blob_by_id(fake_uuid()).await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn get_or_insert_blob_with_valid_params_returns_ok() {
        let content = fake_text_bytes();

        let result = get_or_insert_blob(&content).await;

        assert!(result.is_ok());

        let blob = result.unwrap();

        assert_eq!(blob.size_bytes, content.len() as i64);

        let blob_read = blob.read_file().await;

        assert!(blob_read.is_ok());

        let blob_content = blob_read.unwrap();

        assert_eq!(blob_content, content);
    }
}
