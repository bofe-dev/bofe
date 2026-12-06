use axum::body::Bytes;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Result};

use bofe_core::commands;
use bofe_core::enums::PolarWebhookEventType;
use bofe_core::models::PolarSubscription;

use crate::helpers::OrHttpError;

#[allow(clippy::result_large_err)]
#[tracing::instrument(skip_all)]
pub async fn post_webhook_polar(headers: HeaderMap, body: Bytes) -> Result<impl IntoResponse> {
    let webhook_event = commands::handle_polar_webhook_event(&body, &headers)
        .await
        .or_forbidden()?;

    match webhook_event.r#type {
        PolarWebhookEventType::SubscriptionActive
        | PolarWebhookEventType::SubscriptionUncanceled
        | PolarWebhookEventType::SubscriptionCanceled
        | PolarWebhookEventType::SubscriptionCycled
        | PolarWebhookEventType::SubscriptionRevoked => {
            let polar_subscription: PolarSubscription =
                serde_json::from_value(webhook_event.data).or_internal_server_error()?;
            let user = commands::get_user_by_id(polar_subscription.customer.external_id)
                .await
                .or_bad_request()?;

            commands::update_user_polar_subscription_data(&user, &polar_subscription)
                .await
                .or_bad_request()?;
        }
    }

    Ok(StatusCode::ACCEPTED)
}
