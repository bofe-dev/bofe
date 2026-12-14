use async_graphql::{ID, Object, Result};
use time::OffsetDateTime;

use crate::models::Session;

use super::UserObject;

pub struct SessionObject<'a>(pub Session<'a>);

#[Object]
impl SessionObject<'_> {
    async fn id(&self) -> ID {
        self.0.id.into()
    }

    async fn user(&self) -> Result<UserObject<'_>> {
        Ok(self.0.user().await.map(UserObject)?)
    }

    async fn token(&self) -> &str {
        &self.0.token
    }

    async fn expires_at(&self) -> OffsetDateTime {
        self.0.expires_at
    }

    async fn refreshed_at(&self) -> Option<OffsetDateTime> {
        self.0.refreshed_at
    }

    async fn created_at(&self) -> OffsetDateTime {
        self.0.created_at
    }

    async fn updated_at(&self) -> Option<OffsetDateTime> {
        self.0.updated_at
    }
}
