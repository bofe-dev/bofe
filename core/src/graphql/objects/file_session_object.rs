use async_graphql::{ID, Object};
use chrono::{DateTime, Utc};

use crate::models::FileSession;

pub struct FileSessionObject<'a>(pub FileSession<'a>);

#[Object]
impl FileSessionObject<'_> {
    async fn id(&self) -> ID {
        self.0.id.into()
    }

    async fn token(&self) -> &str {
        &self.0.token
    }

    async fn expires_at(&self) -> DateTime<Utc> {
        self.0.expires_at
    }

    async fn created_at(&self) -> DateTime<Utc> {
        self.0.created_at
    }

    async fn updated_at(&self) -> Option<DateTime<Utc>> {
        self.0.updated_at
    }
}
