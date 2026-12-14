use bytesize::ByteSize;
use time::OffsetDateTime;

use crate::config::{BILLING_CONFIG, POLAR_CONFIG};
use crate::models::{UsageBilling, User};
use crate::params::PolarEventParams;

use super::{get_user_by_id, ingest_polar_events};

pub async fn get_current_usage_billing(user: &User<'_>) -> sqlx::Result<UsageBilling> {
    let db_pool = crate::db_pool().await;

    sqlx::query_as!(
        UsageBilling,
        "SELECT * FROM usage_billings WHERE user_id = $1 AND finished_at IS NULL ORDER BY started_at DESC LIMIT 1",
        user.id
    )
    .fetch_one(db_pool)
    .await
}

pub async fn insert_usage_billing(user: &User<'_>, started_at: OffsetDateTime) -> sqlx::Result<()> {
    let billable_used_space: ByteSize = user.billable_used_space().await?;
    let current_usage_billing = get_current_usage_billing(user).await;

    if let Ok(ref usage_billing) = current_usage_billing
        && (started_at <= usage_billing.started_at || billable_used_space == usage_billing.size())
    {
        return Err(sqlx::Error::InvalidArgument("Invalid usage billing".to_owned()));
    }

    let db_pool = crate::db_pool().await;

    let _ = sqlx::query!(
        "UPDATE usage_billings SET finished_at = $2 WHERE user_id = $1 AND finished_at IS NULL",
        user.id,    // $1
        started_at, // $2
    )
    .execute(db_pool)
    .await;

    if billable_used_space.0 > 0 {
        sqlx::query!(
            "INSERT INTO usage_billings (user_id, size_bytes, started_at) VALUES ($1, $2, $3)",
            user.id,                      // $1
            billable_used_space.0 as i64, // $2
            started_at,                   // $3
        )
        .execute(db_pool)
        .await?;
    }

    Ok(())
}

pub async fn get_all_unnotified_usage_billings() -> sqlx::Result<Vec<UsageBilling>> {
    let db_pool = crate::db_pool().await;

    sqlx::query_as!(UsageBilling, "SELECT * FROM usage_billings WHERE notified_at IS NULL",)
        .fetch_all(db_pool)
        .await
}

pub async fn notify_usage_billings() -> anyhow::Result<()> {
    let db_pool = crate::db_pool().await;

    let unbilled_usages = sqlx::query!(
        r#"SELECT user_id, FLOOR(SUM(units))::bigint AS "units!" FROM (
                SELECT
                    user_id,
                    (
                        (
                            size_bytes
                            * (EXTRACT(EPOCH FROM (COALESCE(finished_at, current_timestamp) - started_at)) / 3600.0)
                            * $1::float8
                        ) / $2::float8
                    ) AS units
                FROM usage_billings WHERE notified_at IS NULL
            ) GROUP BY user_id HAVING SUM(units) > 0"#,
        BILLING_CONFIG.price_byte_hour.amount(), // $1
        POLAR_CONFIG.price_unit.amount()         // $2
    )
    .fetch_all(db_pool)
    .await?;

    let mut events = vec![];

    for usage_billing in &unbilled_usages {
        events.push(PolarEventParams {
            name: "usage_units".to_owned(),
            external_customer_id: usage_billing.user_id,
            metadata: serde_json::json!({ "units": usage_billing.units }),
        });
    }

    ingest_polar_events(events).await?;

    for usage_billing in unbilled_usages {
        let user = get_user_by_id(usage_billing.user_id).await?;

        set_notified_usage_billings(&user).await?;
    }

    Ok(())
}

pub async fn set_notified_usage_billings(user: &User<'_>) -> sqlx::Result<()> {
    let now = OffsetDateTime::now_utc();
    let db_pool = crate::db_pool().await;

    // Finish and bill the specific usage
    sqlx::query!(
        "UPDATE usage_billings SET finished_at = COALESCE(finished_at, $2), notified_at = $2 WHERE user_id = $1",
        user.id,
        now,
    )
    .execute(db_pool)
    .await?;

    // Insert new usage billing
    let _ = insert_usage_billing(user, now).await;

    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::test_utils::insert_test_user;

    use super::*;

    #[tokio::test(flavor = "multi_thread")]
    async fn get_current_usage_billing_without_usage_returns_row_not_found() {
        let user = insert_test_user(None).await;

        let result = get_current_usage_billing(&user).await;

        assert!(matches!(result, Err(sqlx::Error::RowNotFound)));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_usage_billing_with_zero_billable_space_does_not_create_usage() {
        let user = insert_test_user(None).await;

        insert_usage_billing(&user, OffsetDateTime::now_utc()).await.unwrap();

        assert!(matches!(
            get_current_usage_billing(&user).await,
            Err(sqlx::Error::RowNotFound)
        ));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_all_unnotified_usage_billings_without_usage_returns_empty() {
        let result = get_all_unnotified_usage_billings().await.unwrap();

        assert!(result.is_empty());
    }
}
