use std::borrow::Cow;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::commands;

use super::{FileApplication, FileNode, Session, User};

#[derive(Clone, Deserialize, Serialize)]
pub struct FileSession<'a> {
    pub id: Uuid,
    pub file_application_id: Uuid,
    pub session_id: Uuid,
    pub file_node_id: Uuid,
    #[serde(skip_serializing)]
    pub(crate) token: Cow<'a, str>,
    pub ip_address: String,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
}

impl FileSession<'_> {
    pub async fn file_application<'a>(&self) -> sqlx::Result<FileApplication<'a>> {
        commands::get_file_application_by_id(self.file_application_id).await
    }

    pub async fn session<'a>(&self) -> sqlx::Result<Session<'a>> {
        commands::get_session_by_id(self.session_id).await
    }

    pub async fn user<'a>(&self) -> sqlx::Result<User<'a>> {
        self.session().await?.user().await
    }

    pub async fn file_node<'a>(&self) -> sqlx::Result<FileNode<'a>> {
        commands::get_file_by_id(self.file_node_id).await
    }

    pub async fn encrypted_token(&self) -> anyhow::Result<String> {
        self.file_application().await?.jwe_encrypt(&self.token)
    }

    pub fn with_file_application(self, file_application: &FileApplication<'_>) -> sqlx::Result<Self> {
        if self.file_application_id != file_application.id {
            return Err(sqlx::Error::RowNotFound);
        }

        Ok(self)
    }

    pub fn with_file_node(self, file_node: &FileNode<'_>) -> sqlx::Result<Self> {
        self.with_file_node_id(file_node.id)
    }

    pub fn with_file_node_id(self, id: Uuid) -> sqlx::Result<Self> {
        if self.file_node_id != id {
            return Err(sqlx::Error::RowNotFound);
        }

        Ok(self)
    }
}
