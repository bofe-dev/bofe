use std::borrow::Cow;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::commands;
use crate::models::{FileNode, User};

#[derive(Deserialize, Serialize)]
pub struct FileAccess<'a> {
    pub id: Uuid,
    pub user_id: Option<Uuid>,
    pub file_node_id: Uuid,
    pub(crate) token: Cow<'a, str>,
    pub can_write: bool,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

impl FileAccess<'_> {
    pub async fn user<'a>(&self) -> sqlx::Result<Option<User<'a>>> {
        if let Some(id) = self.user_id {
            Ok(Some(commands::get_user_by_id(id).await?))
        } else {
            Ok(None)
        }
    }

    pub async fn file_node(&self) -> sqlx::Result<FileNode<'_>> {
        commands::get_file_by_id(self.file_node_id).await
    }

    pub fn with_file_node(self, file_node: &FileNode<'_>) -> sqlx::Result<Self> {
        if self.file_node_id != file_node.id {
            return Err(sqlx::Error::RowNotFound);
        }

        Ok(self)
    }
}
