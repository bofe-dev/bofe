use async_graphql::{ID, Object};
use url::Url;

use crate::{enums::PolarCheckoutSessionStatus, models::PolarCheckoutSession};

pub struct PolarCheckoutSessionObject(pub PolarCheckoutSession);

#[Object]
impl PolarCheckoutSessionObject {
    async fn id(&self) -> ID {
        self.0.id.into()
    }

    async fn status(&self) -> PolarCheckoutSessionStatus {
        self.0.status
    }

    async fn url(&self) -> Url {
        self.0.url.clone()
    }
}
