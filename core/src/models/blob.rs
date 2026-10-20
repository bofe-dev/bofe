use std::borrow::Cow;
use std::path::PathBuf;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tokio::fs::File;
use uuid::Uuid;

use crate::commands;
use crate::config::BLOB_CONFIG;
use crate::enums::BlobFileType;

#[derive(Deserialize, Serialize)]
pub struct Blob<'a> {
    pub id: Uuid,
    pub file_type: BlobFileType,
    pub size_bytes: i64,
    pub sha256_checksum: Cow<'a, str>,
    pub created_at: DateTime<Utc>,
}

impl Blob<'_> {
    pub(crate) fn directory(&self) -> PathBuf {
        BLOB_CONFIG.base_path.join(format!("{}", self.id))
    }

    pub(crate) fn path(&self) -> PathBuf {
        self.directory().join(format!("default.{}", self.file_type.extension()))
    }

    pub fn thumbnail_file_type(&self) -> BlobFileType {
        match self.file_type {
            BlobFileType::ImagePng | BlobFileType::ImageSvgXml => BlobFileType::ImagePng,
            BlobFileType::ImageWebp => BlobFileType::ImageWebp,
            _ => BlobFileType::ImageJpeg,
        }
    }

    pub(crate) fn thumbnail_path(&self, width: u16, height: u16) -> PathBuf {
        self.directory().join(format!(
            "thumbnail-{width}x{height}.{}",
            self.thumbnail_file_type().extension()
        ))
    }

    pub async fn open_file(&self) -> std::io::Result<File> {
        File::open(self.path()).await
    }

    pub async fn open_thumbnail_file(&self, width: u16, height: u16) -> anyhow::Result<File> {
        commands::get_or_create_blob_thumbnail(self, width, height).await
    }

    pub(crate) async fn read_file(&self) -> std::io::Result<Vec<u8>> {
        tokio::fs::read(self.path()).await
    }
}
