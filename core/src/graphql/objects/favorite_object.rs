use async_graphql::{Context, ID, Object, Result};
use time::OffsetDateTime;

use crate::graphql::context::ContextExt;
use crate::models::Favorite;

use super::FileNodeObject;

pub struct FavoriteObject(pub Favorite);

#[Object]
impl FavoriteObject {
    async fn id(&self) -> ID {
        self.0.id.into()
    }

    async fn file_node(&self, ctx: &Context<'_>) -> Result<FileNodeObject<'_>> {
        let target_user = ctx.user_opt();

        Ok(self
            .0
            .file_node()
            .await?
            .with_visibility_to(target_user)
            .map(FileNodeObject)?)
    }

    async fn created_at(&self) -> OffsetDateTime {
        self.0.created_at
    }
}
