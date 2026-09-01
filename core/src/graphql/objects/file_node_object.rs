use async_graphql::Error;
use async_graphql::{ID, Object, Result};
use chrono::{DateTime, Utc};

use crate::enums::FileNodeVisibility;
use crate::models::FileNode;

use super::UserObject;

pub struct FileNodeObject<'a>(pub FileNode<'a>);

#[Object]
impl FileNodeObject<'_> {
    async fn id(&self) -> ID {
        self.0.id.into()
    }

    async fn user(&self) -> Result<UserObject<'_>> {
        Ok(self.0.user().await.map(UserObject)?)
    }

    async fn parent(&self) -> Option<Result<FileNodeObject<'_>>> {
        self.0
            .parent()
            .await
            .map(|parent| parent.map(FileNodeObject).map_err(|e| Error::new(e.to_string())))
    }

    async fn name(&self) -> &str {
        &self.0.name
    }

    async fn visibility(&self) -> FileNodeVisibility {
        self.0.visibility
    }

    async fn created_at(&self) -> DateTime<Utc> {
        self.0.created_at
    }

    async fn updated_at(&self) -> Option<DateTime<Utc>> {
        self.0.updated_at
    }
}
