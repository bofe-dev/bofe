use std::path::PathBuf;
use std::process::Command;

use bytes::Bytes;
use bytesize::ByteSize;
use cached::AsyncRedisCache;
use cached::macros::concurrent_cached;
use image::imageops::FilterType;
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};
use resvg::tiny_skia::Pixmap;
use resvg::usvg::{self, Transform};
use sha2::{Digest, Sha256};
use tokio::fs::File;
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

pub(crate) async fn get_or_create_blob_thumbnail(blob: &Blob<'_>, width: u16, height: u16) -> anyhow::Result<File> {
    let thumbnail_path = blob.thumbnail_path(width, height);

    if thumbnail_path.exists() {
        return Ok(File::open(&thumbnail_path).await?);
    }

    if !(2..=1024).contains(&width)
        || (width & (width - 1) != 0)
        || !(2..=1024).contains(&height)
        || (height & (height - 1) != 0)
    {
        return Err(anyhow::anyhow!(
            "Invalid thumbnail dimensions: width={width} height={height}"
        ));
    }

    std::fs::create_dir_all(blob.thumbnails_directory())?;

    match blob.file_type {
        BlobFileType::ApplicationPdf => create_blob_document_thumbnail(blob, width, height),
        BlobFileType::ImageApng
        | BlobFileType::ImageAvif
        | BlobFileType::ImageBmp
        | BlobFileType::ImageGif
        | BlobFileType::ImageIco
        | BlobFileType::ImageJpeg
        | BlobFileType::ImagePng
        | BlobFileType::ImageWebp => create_blob_image_thumbnail(blob, width, height),
        BlobFileType::ImageSvgXml => create_blob_image_svg_thumbnail(blob, width, height).await,
        BlobFileType::VideoMp4 | BlobFileType::VideoOgg | BlobFileType::VideoWebm => {
            create_blob_video_thumbnail(blob, width, height)
        }
        _ => Err(anyhow::anyhow!("This file type does not support thumbnails")),
    }?;

    Ok(File::open(&thumbnail_path).await?)
}

fn create_blob_document_thumbnail(blob: &Blob, width: u16, height: u16) -> anyhow::Result<()> {
    let blob_path = blob.path();
    let source_path = blob_path.to_string_lossy();

    let pdfinfo_output = Command::new("pdfinfo")
        .arg(source_path.to_string())
        .output()
        .unwrap()
        .stdout;

    let pdfinfo_str = String::from_utf8(pdfinfo_output)?;

    let mut page_size = pdfinfo_str
        .lines()
        .find(|line| line.starts_with("Page size:"))
        .ok_or_else(|| anyhow::anyhow!("Could not get page size"))?
        .trim_start_matches("Page size: ")
        .trim()
        .split(" ");
    let page_width = page_size
        .next()
        .ok_or_else(|| anyhow::anyhow!("Could not get page width"))?
        .parse::<f32>()?;
    let page_height = page_size
        .nth(1)
        .ok_or_else(|| anyhow::anyhow!("Could not parse page height"))?
        .parse::<f32>()?;
    let max_width = page_width.min(width as f32);
    let max_height = page_height.min(height as f32);
    let page_aspect_ratio = page_width / page_height;
    let cur_aspect_ratio = max_width / max_height;
    let (max_width, max_height) = if cur_aspect_ratio > page_aspect_ratio {
        ((max_height / page_height * page_width) as u16, max_height as u16)
    } else if cur_aspect_ratio < page_aspect_ratio {
        (max_width as u16, (max_width / page_width * page_height) as u16)
    } else {
        (max_width as u16, max_height as u16)
    };

    let thumbnail_path = blob.thumbnail_path(width, height);

    let _ = Command::new("pdftoppm")
        .args([
            "-f",
            "1",
            "-l",
            "1",
            "-scale-to-x",
            &max_width.to_string(),
            "-scale-to-y",
            &max_height.to_string(),
            "-jpeg",
            "-singlefile",
            &source_path,
            thumbnail_path.to_string_lossy().trim_end_matches(".jpg"),
        ])
        .output()?;

    Ok(())
}

fn create_blob_image_thumbnail(blob: &Blob, width: u16, height: u16) -> anyhow::Result<()> {
    let mut image_decoder = ImageReader::open(blob.path())?.with_guessed_format()?.into_decoder()?;

    let (img_width, img_height) = image_decoder.dimensions();

    let max_width = std::cmp::min(width as u32, img_width);
    let max_height = std::cmp::min(height as u32, img_height);
    let orientation = image_decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let mut dynamic_image = DynamicImage::from_decoder(image_decoder)?;

    dynamic_image.apply_orientation(orientation);

    let image_format = match blob.thumbnail_file_type() {
        BlobFileType::ImageIco => ImageFormat::Ico,
        BlobFileType::ImagePng => ImageFormat::Png,
        BlobFileType::ImageWebp => ImageFormat::WebP,
        _ => ImageFormat::Jpeg,
    };

    let thumbnail_path = blob.thumbnail_path(width, height);

    dynamic_image
        .resize(max_width, max_height, FilterType::CatmullRom)
        .save_with_format(&thumbnail_path, image_format)?;

    Ok(())
}

async fn create_blob_image_svg_thumbnail(blob: &Blob<'_>, width: u16, height: u16) -> anyhow::Result<()> {
    let svg_data = blob.read_file().await?;

    let tree = usvg::Tree::from_data(&svg_data, &usvg::Options::default(), &usvg::Resolvers::default())?;
    let mut pixmap = Pixmap::new(width as u32, height as u32).expect("Could not create pixmap");

    resvg::render(
        &tree,
        Transform::from_scale(width as f32 / tree.size().width(), height as f32 / tree.size().height()),
        &mut pixmap.as_mut(),
    );

    let thumbnail_path = blob.thumbnail_path(width, height);

    pixmap.save_png(&thumbnail_path)?;

    Ok(())
}

fn create_blob_video_thumbnail(blob: &Blob, width: u16, height: u16) -> anyhow::Result<()> {
    let blob_path = blob.path();
    let source_path = blob_path.to_string_lossy();

    let duration_out = Command::new("ffprobe")
        .args([
            "-show_entries",
            "format=duration",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
            &source_path,
        ])
        .output()?
        .stdout;
    let duration_str = String::from_utf8(duration_out)?;
    let duration = duration_str.trim().parse::<f32>()?;
    let specified_time = (duration / 2.0).to_string();
    let thumbnail_path = blob.thumbnail_path(width, height);

    let _ = Command::new("ffmpeg")
        .args([
            "-i",
            &source_path,
            "-vf",
            format!(
                "scale='min({},iw):min({},ih):force_original_aspect_ratio=decrease'",
                width, height
            )
            .as_str(),
            "-vframes",
            "1",
            "-update",
            "true",
            "-ss",
            &specified_time,
            &thumbnail_path.to_string_lossy(),
        ])
        .output()?;

    Ok(())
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
