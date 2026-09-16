use std::borrow::Cow;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use url::Url;
use uuid::Uuid;

use crate::config::FILE_CONFIG;
use crate::enums::FileNodeVisibility;
use crate::{commands, enums::BlobFileType};

use super::{Blob, User};

#[derive(Deserialize, Serialize)]
pub struct FileNode<'a> {
    pub id: Uuid,
    pub user_id: Uuid,
    pub parent_id: Option<Uuid>,
    pub blob_id: Option<Uuid>,
    pub name: Cow<'a, str>,
    pub visibility: FileNodeVisibility,
    pub trashed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
}

impl FileNode<'_> {
    pub async fn user(&self) -> sqlx::Result<User<'_>> {
        commands::get_user_by_id(self.user_id).await
    }

    pub async fn parent(&self) -> sqlx::Result<Option<FileNode<'_>>> {
        Ok(if let Some(parent_id) = self.parent_id {
            Some(commands::get_folder_by_id(parent_id).await?)
        } else {
            None
        })
    }

    pub async fn blob(&self) -> sqlx::Result<Option<Blob<'_>>> {
        Ok(if let Some(blob_id) = self.blob_id {
            Some(commands::get_blob_by_id(blob_id).await?)
        } else {
            None
        })
    }

    pub async fn file_type(&self) -> sqlx::Result<Option<BlobFileType>> {
        Ok(self.blob().await?.map(|blob| blob.file_type))
    }

    pub fn name_without_extension(&self) -> &str {
        self.name.split('.').collect::<Vec<&str>>()[0]
    }

    pub fn url(&self) -> Result<Option<Url>, url::ParseError> {
        Ok(if self.is_file() {
            Some(FILE_CONFIG.base_url.join(&format!("{}/", self.id))?)
        } else {
            None
        })
    }

    pub async fn thumbnail_url(&self, width: u16, height: u16) -> anyhow::Result<Option<Url>> {
        Ok(
            if let Some(url) = self.url()?
                && self
                    .file_type()
                    .await?
                    .map(|file_type| file_type.support_thumbnails())
                    .unwrap_or_default()
            {
                Some(url.join(&format!("thumbnail/?width={width}&height={height}"))?)
            } else {
                None
            },
        )
    }

    pub fn is_file(&self) -> bool {
        self.blob_id.is_some()
    }

    pub fn is_folder(&self) -> bool {
        self.blob_id.is_none()
    }

    pub async fn is_trashed(&self) -> bool {
        commands::file_node_is_trashed(self).await
    }

    pub fn is_visible_to(&self, user: Option<&User<'_>>) -> bool {
        match self.visibility {
            FileNodeVisibility::Public => true,
            FileNodeVisibility::Users => user.is_some(),
            FileNodeVisibility::Private => user.map(|u| u.id) == Some(self.user_id),
        }
    }
}
