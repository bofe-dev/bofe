use async_graphql::{Context, ID, Object, Result};
use chrono::{DateTime, Utc};
use url::Url;

use crate::enums::{BlobFileType, FileNodeVisibility};
use crate::graphql::context::ContextExt;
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

    async fn parent(&self) -> Result<Option<FileNodeObject<'_>>> {
        Ok(self.0.parent().await?.map(FileNodeObject))
    }

    async fn name(&self) -> &str {
        &self.0.name
    }

    async fn url(&self, ctx: &Context<'_>, #[graphql(default = false)] can_write: bool) -> Result<Option<Url>> {
        let user_opt = ctx.user_opt();

        Ok(self.0.url(user_opt, can_write).await?)
    }

    async fn thumbnail_url(
        &self,
        ctx: &Context<'_>,
        #[graphql(default = 256)] width: u16,
        #[graphql(default = 256)] height: u16,
    ) -> Result<Option<Url>> {
        let user_opt = ctx.user_opt();

        Ok(self.0.thumbnail_url(user_opt, width, height).await?)
    }

    async fn visibility(&self) -> FileNodeVisibility {
        self.0.visibility
    }

    async fn file_type(&self) -> Result<Option<BlobFileType>> {
        Ok(self.0.file_type().await?)
    }

    async fn is_file(&self) -> bool {
        self.0.is_file()
    }

    async fn is_folder(&self) -> bool {
        self.0.is_folder()
    }

    async fn created_at(&self) -> DateTime<Utc> {
        self.0.created_at
    }

    async fn updated_at(&self) -> Option<DateTime<Utc>> {
        self.0.updated_at
    }
}
