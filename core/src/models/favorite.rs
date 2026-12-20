use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::commands;

use crate::models::User;

use super::FileNode;

#[derive(Deserialize, Serialize)]
pub struct Favorite {
    pub id: Uuid,
    pub user_id: Uuid,
    pub file_node_id: Uuid,
    pub created_at: OffsetDateTime,
}

impl Favorite {
    pub async fn file_node(&self) -> sqlx::Result<FileNode<'_>> {
        commands::get_file_node_by_id(self.file_node_id).await
    }

    pub fn with_user(self, user: &User<'_>) -> sqlx::Result<Self> {
        if self.user_id != user.id {
            return Err(sqlx::Error::RowNotFound);
        }

        Ok(self)
    }
}
