use serde::Deserialize;

#[derive(async_graphql::Enum, Clone, Copy, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum PolarCheckoutSessionStatus {
    Open,
    Expired,
    Confirmed,
    Succeeded,
    Failed,
}

impl PolarCheckoutSessionStatus {
    pub fn succeeded(&self) -> bool {
        *self == Self::Succeeded
    }
}

#[derive(Deserialize)]
pub enum PolarWebhookEventType {
    #[serde(rename = "subscription.created")]
    SubscriptionCreated,
}
