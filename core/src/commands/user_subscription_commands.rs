use std::net::IpAddr;

use bytesize::ByteSize;

use crate::commands::{delete_user_cache, delete_user_space_cache};
use crate::config::{BILLING_CONFIG, POLAR_CONFIG};
use crate::models::{PolarCheckoutSession, PolarSubscription, PolarSubscriptionMetadata, User};
use crate::params::{PolarCheckoutSessionParams, PolarCustomerBillingAddressParams};

use super::create_polar_checkout_session;

pub async fn update_user_polar_subscription(
    user: &User<'_>,
    polar_subscription: &PolarSubscription,
) -> anyhow::Result<bool> {
    let db_pool = crate::db_pool().await;

    sqlx::query!(
        "UPDATE users SET polar_subscription_id = $2, total_space_bytes = $3 WHERE disabled_at IS NULL AND id = $1",
        user.id,                                          // $1
        polar_subscription.id,                            // $2
        polar_subscription.metadata.total_space.0 as i64, // $3
    )
    .execute(db_pool)
    .await?;

    delete_user_cache(user).await;
    delete_user_space_cache(user).await;

    Ok(true)
}

pub(crate) async fn create_polar_checkout_for_subscription(
    user: &User<'_>,
    client_ip: IpAddr,
    total_space: ByteSize,
) -> anyhow::Result<PolarCheckoutSession> {
    if total_space <= BILLING_CONFIG.free_quota || total_space > BILLING_CONFIG.max_quota {
        return Err(anyhow::anyhow!("Invalid total space"));
    }

    create_polar_checkout_session(PolarCheckoutSessionParams {
        products: vec![POLAR_CONFIG.product_id],
        external_customer_id: user.id,
        customer_name: user.full_name.to_string(),
        customer_email: user.email.to_string(),
        customer_ip_address: client_ip,
        customer_billing_name: user.full_name.to_string(),
        customer_billing_address: PolarCustomerBillingAddressParams {
            country: user.country_code,
            line1: None,
            line2: None,
            postal_code: None,
            city: None,
            state: None,
        },
        metadata: PolarSubscriptionMetadata { total_space },
        success_url: POLAR_CONFIG.success_url.clone(),
    })
    .await
}
