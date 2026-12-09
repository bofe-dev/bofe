use std::net::IpAddr;

use bytesize::{ByteSize, GIB};

use crate::config::POLAR_CONFIG;
use crate::enums::{CountryCode, LanguageCode};
use crate::models::{PolarCheckoutSession, PolarSubscription, PolarSubscriptionMetadata, User};
use crate::params::{PolarCheckoutSessionParams, PolarCustomerBillingAddressParams, PolarSubscriptionParams};

use super::{create_polar_checkout_session, delete_user_cache, delete_user_space_cache, update_polar_subscription};

pub async fn cancel_user_polar_subscription<'a>(user: &User<'a>) -> anyhow::Result<User<'a>> {
    let Some(polar_subscription_id) = user.polar_subscription_id else {
        return Err(anyhow::anyhow!("Could not find polar subscription id"));
    };

    if user.polar_subscription_is_canceled() || !user.polar_subscription_is_active() {
        return Err(anyhow::anyhow!("Polar subscription is already canceled"));
    }

    if !user.polar_subscription_is_cancelable().await? {
        return Err(anyhow::anyhow!("Used space exceeds free quota"));
    }

    let polar_subscription = update_polar_subscription(
        polar_subscription_id,
        PolarSubscriptionParams {
            cancel_at_period_end: true,
        },
    )
    .await?;

    update_user_polar_subscription_data(user, &polar_subscription).await
}

pub(crate) async fn create_polar_checkout_for_subscription(
    user: &User<'_>,
    client_ip: IpAddr,
    total_space: ByteSize,
) -> anyhow::Result<PolarCheckoutSession> {
    if user.polar_subscription_is_active() {
        return Err(anyhow::anyhow!("Polar subscription is already active"));
    }

    validate_user_total_space(user, total_space).await?;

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
        require_billing_address: true,
        success_url: POLAR_CONFIG.success_url.clone(),
    })
    .await
}

pub async fn restore_user_polar_subscription<'a>(user: &User<'a>) -> anyhow::Result<User<'a>> {
    let Some(polar_subscription_id) = user.polar_subscription_id else {
        return Err(anyhow::anyhow!("Could not find polar subscription id"));
    };

    if !user.polar_subscription_is_canceled() || !user.polar_subscription_is_active() {
        return Err(anyhow::anyhow!("Could not find canceled Polar subscription"));
    }

    let polar_subscription = update_polar_subscription(
        polar_subscription_id,
        PolarSubscriptionParams {
            cancel_at_period_end: false,
        },
    )
    .await?;

    update_user_polar_subscription_data(user, &polar_subscription).await
}

pub async fn update_user_polar_subscription_data<'a>(
    user: &User<'a>,
    polar_subscription: &PolarSubscription,
) -> anyhow::Result<User<'a>> {
    let (
        polar_subscription_id,
        polar_subscription_canceled_at,
        polar_subscription_started_at,
        polar_subscription_ends_at,
        total_space_bytes,
    ) = if polar_subscription.ended_at.is_none() {
        (
            Some(polar_subscription.id),
            polar_subscription.canceled_at,
            polar_subscription.started_at,
            polar_subscription.ends_at,
            polar_subscription.metadata.total_space.max(user.total_space()).0 as i64,
        )
    } else {
        (None, None, None, None, user.free_quota().0 as i64)
    };

    if user.polar_subscription_id == polar_subscription_id
        && user.polar_subscription_canceled_at == polar_subscription_canceled_at
        && user.polar_subscription_started_at == polar_subscription_started_at
        && user.polar_subscription_ends_at == polar_subscription_ends_at
        && user.total_space_bytes == total_space_bytes
    {
        return Ok(user.clone());
    }

    let db_pool = crate::db_pool().await;

    let updated_user = sqlx::query_as!(
        User,
        r#"UPDATE users
        SET
            polar_subscription_id = $2,
            polar_subscription_canceled_at = $3,
            polar_subscription_started_at = $4,
            polar_subscription_ends_at = $5,
            total_space_bytes = $6
        WHERE disabled_at IS NULL AND id = $1
        RETURNING
            id,
            username,
            email,
            email_verified_at,
            encrypted_password,
            full_name,
            display_name,
            birthdate,
            language_code AS "language_code!: LanguageCode",
            country_code AS "country_code!: CountryCode",
            avatar_image_blob_id,
            total_space_bytes,
            free_quota_bytes,
            polar_subscription_id,
            polar_subscription_canceled_at,
            polar_subscription_started_at,
            polar_subscription_ends_at,
            created_at,
            updated_at"#,
        user.id,                        // $1
        polar_subscription_id,          // $2
        polar_subscription_canceled_at, // $3
        polar_subscription_started_at,  // $4
        polar_subscription_ends_at,     // $5
        total_space_bytes,              // $6
    )
    .fetch_one(db_pool)
    .await?;

    delete_user_cache(user).await;
    delete_user_space_cache(user).await;

    Ok(updated_user)
}

pub async fn update_user_total_space<'a>(user: &User<'a>, total_space: ByteSize) -> anyhow::Result<User<'a>> {
    if !user.polar_subscription_is_active() || user.polar_subscription_is_canceled() {
        return Err(anyhow::anyhow!("Could not find active Polar subscription"));
    }

    if user.total_space() == total_space {
        return Ok(user.clone());
    }

    validate_user_total_space(user, total_space).await?;

    let db_pool = crate::db_pool().await;

    let updated_user = sqlx::query_as!(
        User,
        r#"UPDATE users SET total_space_bytes = $2 WHERE disabled_at IS NULL AND id = $1
        RETURNING
            id,
            username,
            email,
            email_verified_at,
            encrypted_password,
            full_name,
            display_name,
            birthdate,
            language_code AS "language_code!: LanguageCode",
            country_code AS "country_code!: CountryCode",
            avatar_image_blob_id,
            total_space_bytes,
            free_quota_bytes,
            polar_subscription_id,
            polar_subscription_canceled_at,
            polar_subscription_started_at,
            polar_subscription_ends_at,
            created_at,
            updated_at"#,
        user.id,              // $1
        total_space.0 as i64, // $2
    )
    .fetch_one(db_pool)
    .await?;

    delete_user_cache(user).await;
    delete_user_space_cache(user).await;

    Ok(updated_user)
}

pub async fn validate_user_total_space(user: &User<'_>, total_space: ByteSize) -> anyhow::Result<()> {
    if !total_space.as_u64().is_multiple_of(GIB) || !(user.min_quota().await?..=user.max_quota()).contains(&total_space)
    {
        return Err(anyhow::anyhow!("Invalid total space".to_owned()));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::test_utils::*;

    use super::*;

    #[tokio::test(flavor = "multi_thread")]
    async fn validate_user_total_space_with_whole_gib_in_range_returns_ok() {
        let user = insert_test_user(None).await;
        let min_quota = user.min_quota().await.unwrap();

        assert!(validate_user_total_space(&user, min_quota).await.is_ok());
        assert!(
            validate_user_total_space(&user, min_quota + ByteSize::gib(1))
                .await
                .is_ok()
        );
        assert!(validate_user_total_space(&user, user.max_quota()).await.is_ok());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn validate_user_total_space_with_fractional_gib_in_range_returns_err() {
        let user = insert_test_user(None).await;
        let min_quota = user.min_quota().await.unwrap();

        assert!(
            validate_user_total_space(&user, min_quota + ByteSize::mib(512))
                .await
                .is_err()
        );
        assert!(validate_user_total_space(&user, min_quota + ByteSize(1)).await.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn validate_user_total_space_below_min_quota_returns_err() {
        let user = insert_test_user(None).await;
        let min_quota = user.min_quota().await.unwrap();

        assert!(
            validate_user_total_space(&user, min_quota - ByteSize::gib(1))
                .await
                .is_err()
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn validate_user_total_space_above_max_quota_returns_err() {
        let user = insert_test_user(None).await;

        assert!(
            validate_user_total_space(&user, user.max_quota() + ByteSize::gib(1))
                .await
                .is_err()
        );
    }
}
