use bytesize::ByteSize;
use serde::{Deserialize, Serialize};
use url::Url;
use uuid::Uuid;

use crate::enums::{PolarCheckoutSessionStatus, PolarWebhookEventType};

#[derive(Deserialize)]
pub struct PolarCheckoutSession {
    /// The ID of the object.
    pub id: Uuid,
    /// Status of the checkout session.
    pub status: PolarCheckoutSessionStatus,
    /// URL where the customer can access the checkout session.
    pub url: Url,
    pub metadata: serde_json::Value,
    /// ID of the customer in your system. If a matching customer exists on Polar, the resulting order will be linked to this customer. Otherwise, a new customer will be created with this external ID set.
    pub external_customer_id: Uuid,
    pub subscription_id: Option<Uuid>,
}

#[derive(Deserialize)]
pub struct PolarCustomer {
    /// The ID of the customer.
    pub id: Uuid,
    /// The ID of the customer in your system. This must be unique within the organization. Once set, it can't be updated.
    pub external_id: Uuid,
}

#[derive(Deserialize)]
pub struct PolarSubscription {
    /// The ID of the object.
    pub id: Uuid,
    pub customer: PolarCustomer,
    pub metadata: PolarSubscriptionMetadata,
}

#[derive(Deserialize, Serialize)]
pub struct PolarSubscriptionMetadata {
    pub total_space: ByteSize,
}

#[derive(Deserialize)]
pub struct PolarWebhookEvent {
    pub r#type: PolarWebhookEventType,
    pub data: serde_json::Value,
}
