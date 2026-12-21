use async_graphql::{ID, Object};
use time::OffsetDateTime;

use crate::models::Label;
use crate::types::ColorCode;

pub struct LabelObject<'a>(pub Label<'a>);

#[Object]
impl LabelObject<'_> {
    async fn id(&self) -> ID {
        self.0.id.into()
    }

    async fn name(&self) -> &str {
        &self.0.name
    }

    async fn color_code(&self) -> ColorCode {
        self.0.color_code.clone()
    }

    async fn created_at(&self) -> OffsetDateTime {
        self.0.created_at
    }

    async fn updated_at(&self) -> Option<OffsetDateTime> {
        self.0.updated_at
    }
}
