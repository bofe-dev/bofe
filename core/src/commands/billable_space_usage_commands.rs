use bytesize::ByteSize;
use chrono::{DateTime, Utc};

use crate::models::{BillableSpaceUsage, User};

pub async fn get_current_billable_space_usage(user: &User<'_>) -> sqlx::Result<BillableSpaceUsage> {
    let db_pool = crate::db_pool().await;

    sqlx::query_as!(
        BillableSpaceUsage,
        "SELECT * FROM billable_space_usages WHERE user_id = $1 AND finished_at IS NULL ORDER BY started_at DESC LIMIT 1",
        user.id
    )
    .fetch_one(db_pool)
    .await
}

pub async fn insert_billable_space_usage(user: &User<'_>, started_at: DateTime<Utc>) -> sqlx::Result<()> {
    let billable_used_space: ByteSize = user.billable_used_space().await?;
    let current_billable_space_usage = get_current_billable_space_usage(user).await;

    if let Ok(ref billable_space_usage) = current_billable_space_usage
        && (started_at <= billable_space_usage.started_at || billable_used_space == billable_space_usage.size())
    {
        return Err(sqlx::Error::InvalidArgument("Invalid billable space usage".to_owned()));
    }

    let db_pool = crate::db_pool().await;

    let _ = sqlx::query!(
        "UPDATE billable_space_usages SET finished_at = $2 WHERE user_id = $1 AND finished_at IS NULL",
        user.id,    // $1
        started_at, // $2
    )
    .execute(db_pool)
    .await;

    if billable_used_space.0 > 0 {
        sqlx::query!(
            "INSERT INTO billable_space_usages (user_id, size_bytes, started_at) VALUES ($1, $2, $3)",
            user.id,                      // $1
            billable_used_space.0 as i64, // $2
            started_at,                   // $3
        )
        .execute(db_pool)
        .await?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::test_utils::insert_test_user;

    use super::*;

    #[tokio::test(flavor = "multi_thread")]
    async fn get_current_billable_space_usage_without_usage_returns_row_not_found() {
        let user = insert_test_user(None).await;

        let result = get_current_billable_space_usage(&user).await;

        assert!(matches!(result, Err(sqlx::Error::RowNotFound)));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_billable_space_usage_with_zero_billable_space_does_not_create_usage() {
        let user = insert_test_user(None).await;

        insert_billable_space_usage(&user, Utc::now()).await.unwrap();

        assert!(matches!(
            get_current_billable_space_usage(&user).await,
            Err(sqlx::Error::RowNotFound)
        ));
    }
}
