use cached::AsyncRedisCache;
use cached::macros::concurrent_cached;
use chrono::Utc;

use crate::config::FILE_CONFIG;
use crate::constants::CACHE_PREFIX_GET_FILE_ACCESS_BY_TOKEN;
use crate::models::{FileAccess, FileNode, User};

use super::{random_string, redis_cache_store};

#[concurrent_cached(
    map_error = r##"|_| sqlx::Error::RowNotFound"##,
    convert = r#"{ token.to_owned() }"#,
    ty = "AsyncRedisCache<String, FileAccess>",
    create = r##"{ redis_cache_store(CACHE_PREFIX_GET_FILE_ACCESS_BY_TOKEN).await }"##
)]
pub async fn get_file_access_by_token<'a>(token: &str) -> sqlx::Result<FileAccess<'a>> {
    let db_pool = crate::db_pool().await;

    sqlx::query_as!(
        FileAccess,
        "SELECT * FROM file_accesses WHERE token = $1 AND expires_at > current_timestamp LIMIT 1",
        token // $1
    )
    .fetch_one(db_pool)
    .await
}

pub(crate) async fn insert_file_access<'a>(
    user: Option<&User<'_>>,
    file_node: &FileNode<'_>,
    can_write: bool,
) -> sqlx::Result<FileAccess<'a>> {
    if file_node.is_folder || !file_node.is_visible_to(user) {
        return Err(sqlx::Error::InvalidArgument("file_node".to_owned()));
    }

    let user_id = user.map(|u| u.id);

    if can_write && user_id != Some(file_node.user_id) {
        return Err(sqlx::Error::InvalidArgument("can_write".to_owned()));
    }

    let db_pool = crate::db_pool().await;

    let token = random_string(FILE_CONFIG.access_token_length());
    let expires_at = Utc::now() + FILE_CONFIG.access_ttl();

    sqlx::query_as!(
        FileAccess,
        "INSERT INTO file_accesses (user_id, file_node_id, token, can_write, expires_at) VALUES ($1, $2, $3, $4, $5)
        RETURNING *",
        user_id,      // $1
        file_node.id, // $2
        token,        // $3
        can_write,    // $4
        expires_at,   // $5
    )
    .fetch_one(db_pool)
    .await
}

#[cfg(test)]
mod tests {
    use crate::test_utils::{insert_test_file, insert_test_folder, insert_test_user};

    use super::*;

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_file_access_with_valid_params_returns_ok() {
        let file = insert_test_file().await;
        let user = file.user().await.unwrap();

        let result = insert_file_access(Some(&user), &file, true).await;

        assert!(result.is_ok());

        let file_access = result.unwrap();

        assert_eq!(file_access.user_id, Some(user.id));
        assert_eq!(file_access.file_node_id, file.id);
        assert!(file_access.can_write);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_file_access_with_folder_returns_err() {
        let folder = insert_test_folder(None, None).await;
        let user = folder.user().await.unwrap();

        let result = insert_file_access(Some(&user), &folder, true).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_file_access_with_invalid_user_returns_err() {
        let user = insert_test_user(None).await;
        let file = insert_test_file().await;

        let result = insert_file_access(Some(&user), &file, true).await;

        assert!(result.is_err());
    }
}
