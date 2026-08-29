use async_graphql::{ID, Object};
use chrono::{DateTime, Utc};

use crate::models::Application;

pub struct ApplicationObject<'a>(pub Application<'a>);

#[Object]
impl ApplicationObject<'_> {
    async fn id(&self) -> ID {
        self.0.id.into()
    }

    async fn name(&self) -> &str {
        &self.0.name
    }

    async fn is_deprecated(&self) -> bool {
        self.0.is_deprecated()
    }

    async fn expires_at(&self) -> DateTime<Utc> {
        self.0.expires_at
    }

    async fn deprecated_at(&self) -> Option<DateTime<Utc>> {
        self.0.deprecated_at
    }

    async fn created_at(&self) -> DateTime<Utc> {
        self.0.created_at
    }

    async fn updated_at(&self) -> Option<DateTime<Utc>> {
        self.0.updated_at
    }
}
