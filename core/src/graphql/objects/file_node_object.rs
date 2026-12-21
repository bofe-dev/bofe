use async_graphql::{Context, ID, Object, Result};
use time::OffsetDateTime;
use url::Url;

use crate::commands;
use crate::enums::{BlobFileType, BlobKind, FileNodeVisibility};
use crate::graphql::context::ContextExt;
use crate::models::FileNode;

use super::{FavoriteObject, LabelObject, UserObject};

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

    async fn labels(&self) -> Result<Vec<LabelObject<'_>>> {
        Ok(self.0.labels().await?.into_iter().map(LabelObject).collect())
    }

    async fn name_without_extension(&self) -> Result<&str> {
        Ok(self.0.name_without_extension().await?)
    }

    async fn extension(&self) -> Result<Option<String>> {
        Ok(self.0.extension().await?)
    }

    async fn url(&self) -> Result<Option<Url>> {
        Ok(self.0.url().await?)
    }

    async fn thumbnail_url(
        &self,
        #[graphql(default = 256)] width: u16,
        #[graphql(default = 256)] height: u16,
    ) -> Result<Option<Url>> {
        Ok(self.0.thumbnail_url(width, height).await?)
    }

    async fn visibility(&self) -> FileNodeVisibility {
        self.0.visibility
    }

    #[graphql(deprecation = "Use blobFileType instead.")]
    async fn file_type(&self) -> Result<Option<BlobFileType>> {
        Ok(self.0.blob_file_type().await?)
    }

    async fn blob_file_type(&self) -> Result<Option<BlobFileType>> {
        Ok(self.0.blob_file_type().await?)
    }

    async fn blob_kind(&self) -> Result<Option<BlobKind>> {
        Ok(self.0.blob_kind().await?)
    }

    async fn favorite(&self, ctx: &Context<'_>) -> Option<FavoriteObject> {
        let user = ctx.user_opt()?;

        commands::get_favorite_by_user_and_file_node(user, &self.0)
            .await
            .ok()
            .map(FavoriteObject)
    }

    async fn is_file(&self) -> bool {
        self.0.is_file
    }

    async fn is_folder(&self) -> bool {
        self.0.is_folder
    }

    async fn created_at(&self) -> OffsetDateTime {
        self.0.created_at
    }

    async fn updated_at(&self) -> Option<OffsetDateTime> {
        self.0.updated_at
    }
}
