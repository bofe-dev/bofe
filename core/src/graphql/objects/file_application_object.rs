use async_graphql::{ID, Object};
use chrono::{DateTime, Utc};
use url::Url;

use crate::models::FileApplication;

pub struct FileApplicationObject<'a>(pub FileApplication<'a>);

#[Object]
impl FileApplicationObject<'_> {
    async fn id(&self) -> ID {
        self.0.id.into()
    }

    async fn name(&self) -> &str {
        &self.0.name
    }

    async fn url(&self) -> Url {
        self.0.url()
    }

    async fn can_create(&self) -> bool {
        self.0.can_create
    }

    async fn can_update(&self) -> bool {
        self.0.can_update
    }

    async fn created_at(&self) -> DateTime<Utc> {
        self.0.created_at
    }

    async fn updated_at(&self) -> Option<DateTime<Utc>> {
        self.0.updated_at
    }
}
