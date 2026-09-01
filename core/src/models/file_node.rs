use std::borrow::Cow;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::commands;
use crate::enums::FileNodeVisibility;

use super::{Blob, User};

#[derive(Deserialize, Serialize)]
pub struct FileNode<'a> {
    pub id: Uuid,
    pub user_id: Uuid,
    pub parent_id: Option<Uuid>,
    pub blob_id: Option<Uuid>,
    pub name: Cow<'a, str>,
    pub visibility: FileNodeVisibility,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
}

impl FileNode<'_> {
    pub async fn user(&self) -> sqlx::Result<User<'_>> {
        commands::get_user_by_id(self.user_id).await
    }

    pub async fn parent(&self) -> Option<sqlx::Result<FileNode<'_>>> {
        if let Some(parent_id) = self.parent_id {
            Some(commands::get_folder_by_id(parent_id).await)
        } else {
            None
        }
    }

    pub async fn blob(&self) -> Option<sqlx::Result<Blob<'_>>> {
        if let Some(blob_id) = self.blob_id {
            Some(commands::get_blob_by_id(blob_id).await)
        } else {
            None
        }
    }
}
