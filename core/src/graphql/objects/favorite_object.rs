use async_graphql::{ID, Object, Result};
use time::OffsetDateTime;

use crate::models::Favorite;

use super::FileNodeObject;

pub struct FavoriteObject(pub Favorite);

#[Object]
impl FavoriteObject {
    async fn id(&self) -> ID {
        self.0.id.into()
    }

    async fn file_node(&self) -> Result<FileNodeObject<'_>> {
        Ok(self.0.file_node().await.map(FileNodeObject)?)
    }

    async fn created_at(&self) -> OffsetDateTime {
        self.0.created_at
    }
}
