use std::net::IpAddr;

use cached::AsyncRedisCache;
use cached::macros::concurrent_cached;
use chrono::Utc;
use uuid::Uuid;
use validator::Validate;

use crate::constants::{CACHE_PREFIX_GET_SESSION_BY_FULL_TOKEN, CACHE_PREFIX_GET_SESSION_BY_ID};
use crate::enums::CountryCode;
use crate::models::Session;

use crate::config::SESSION_CONFIG;
use crate::models::Application;
use crate::params::SessionParams;

use super::*;

pub(crate) async fn delete_session(session: &Session<'_>) -> sqlx::Result<bool> {
    let db_pool = crate::db_pool().await;

    sqlx::query!(
        "DELETE FROM sessions WHERE id = $1",
        session.id, // $1
    )
    .execute(db_pool)
    .await?;

    delete_session_cache(session).await;

    Ok(true)
}

async fn delete_session_cache(session: &Session<'_>) {
    let full_token = session.full_token();

    tokio::join!(
        GET_SESSION_BY_ID.cache_delete(CACHE_PREFIX_GET_SESSION_BY_ID, &session.id),
        GET_SESSION_BY_FULL_TOKEN.cache_delete(CACHE_PREFIX_GET_SESSION_BY_FULL_TOKEN, &full_token),
    );
}

#[concurrent_cached(
    map_error = r##"|_| sqlx::Error::RowNotFound"##,
    ty = "AsyncRedisCache<Uuid, Session>",
    create = r##"{ redis_cache_store(CACHE_PREFIX_GET_SESSION_BY_ID).await }"##
)]
pub async fn get_session_by_id<'a>(id: Uuid) -> sqlx::Result<Session<'a>> {
    let db_pool = crate::db_pool().await;

    sqlx::query_as!(
        Session,
        r#"SELECT
            id,
            application_id,
            user_id,
            token,
            previous_token,
            ip_address,
            country_code AS "country_code: CountryCode",
            region,
            city,
            expires_at,
            refreshed_at,
            created_at,
            updated_at
        FROM sessions WHERE expires_at > current_timestamp AND id = $1 LIMIT 1"#,
        id
    )
    .fetch_one(db_pool)
    .await
}

#[concurrent_cached(
    map_error = r##"|_| sqlx::Error::RowNotFound"##,
    convert = r#"{ full_token.to_owned() }"#,
    ty = "AsyncRedisCache<String, Session>",
    create = r##"{ redis_cache_store(CACHE_PREFIX_GET_SESSION_BY_FULL_TOKEN).await }"##
)]
pub async fn get_session_by_full_token<'a>(full_token: &str) -> sqlx::Result<Session<'a>> {
    if full_token.is_empty() {
        return Err(sqlx::Error::RowNotFound);
    }

    let mut token_parts = full_token.splitn(2, ':');
    let user_id = token_parts
        .next()
        .and_then(|id| Uuid::try_parse(id).ok())
        .ok_or_else(|| sqlx::Error::InvalidArgument("full_token".to_owned()))?;
    let token = token_parts
        .next()
        .ok_or_else(|| sqlx::Error::InvalidArgument("full_token".to_owned()))?;

    let db_pool = crate::db_pool().await;

    sqlx::query_as!(
        Session,
        r#"SELECT
            id,
            application_id,
            user_id,
            token,
            previous_token,
            ip_address,
            country_code AS "country_code: CountryCode",
            region,
            city,
            expires_at,
            refreshed_at,
            created_at,
            updated_at
        FROM sessions WHERE user_id = $1 AND token = $2 AND expires_at > current_timestamp LIMIT 1"#,
        user_id, // $1
        token,   // $2
    )
    .fetch_one(db_pool)
    .await
}

pub(crate) async fn insert_session<'a>(
    application: &Application<'_>,
    ip_address: &IpAddr,
    params: SessionParams,
) -> ValidatorResult<Session<'a>> {
    params.validate()?;

    let user = authenticate_user(&params.username_or_email, &params.password)
        .await
        .or_validation_errors()?;

    let db_pool = crate::db_pool().await;

    let token = random_string(SESSION_CONFIG.token_length());
    let expires_at = Utc::now() + SESSION_CONFIG.ttl();

    let session = sqlx::query_as!(
        Session,
        r#"INSERT INTO sessions (application_id, user_id, token, ip_address, expires_at) VALUES ($1, $2, $3, $4, $5)
        RETURNING
            id,
            application_id,
            user_id,
            token,
            previous_token,
            ip_address,
            country_code AS "country_code: CountryCode",
            region,
            city,
            expires_at,
            refreshed_at,
            created_at,
            updated_at"#,
        application.id,         // $1
        user.id,                // $2
        token,                  // $3
        ip_address.to_string(), // $4
        expires_at,             // $5
    )
    .fetch_one(db_pool)
    .await
    .or_validation_errors()?;

    crate::jobs_storage().await.push_new_session(&session).await;

    Ok(session)
}

pub(crate) async fn refresh_session<'a>(session: &Session<'_>) -> sqlx::Result<Session<'a>> {
    let db_pool = crate::db_pool().await;

    let token = random_string(SESSION_CONFIG.token_length());
    let expires_at = Utc::now() + SESSION_CONFIG.ttl();

    let session = sqlx::query_as!(
        Session,
        r#"UPDATE sessions SET token = $2, previous_token = token, expires_at = $3, refreshed_at = current_timestamp
        WHERE
            id = $1 AND expires_at > current_timestamp
            AND (created_at < current_timestamp - INTERVAL '1 minute')
            AND (refreshed_at IS NULL OR refreshed_at < current_timestamp - INTERVAL '1 minute')
        RETURNING
            id,
            application_id,
            user_id,
            token,
            previous_token,
            ip_address,
            country_code AS "country_code: CountryCode",
            region,
            city,
            expires_at,
            refreshed_at,
            created_at,
            updated_at"#,
        session.id, // $1
        token,      // $2
        expires_at, // $3
    )
    .fetch_one(db_pool)
    .await?;

    delete_session_cache(&session).await;

    Ok(session)
}

pub async fn update_session_location<'a>(
    session: &Session<'_>,
    country_code: CountryCode,
    region: &str,
    city: &str,
) -> sqlx::Result<Session<'a>> {
    let db_pool = crate::db_pool().await;

    let session = sqlx::query_as!(
        Session,
        r#"UPDATE sessions SET country_code = $2, region = $3, city = $4 WHERE id = $1
        RETURNING
            id,
            application_id,
            user_id,
            token,
            previous_token,
            ip_address,
            country_code AS "country_code: CountryCode",
            region,
            city,
            expires_at,
            refreshed_at,
            created_at,
            updated_at"#,
        session.id,        // $1
        country_code as _, // $2
        region,            // $3
        city               // $4
    )
    .fetch_one(db_pool)
    .await?;

    delete_session_cache(&session).await;

    Ok(session)
}

#[cfg(test)]
mod tests {
    use crate::test_utils::*;

    use super::*;

    #[tokio::test(flavor = "multi_thread")]
    async fn delete_session_with_valid_params_returns_ok() {
        let session = insert_test_session().await;

        let result = delete_session(&session).await;

        assert!(result.is_ok());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_session_by_id_with_valid_params_returns_ok() {
        let session = insert_test_session().await;

        let result = get_session_by_id(session.id).await;

        assert!(result.is_ok());

        let returned_session = result.unwrap();

        assert_eq!(returned_session.id, session.id);
        assert_eq!(returned_session.user_id, session.user_id);
    }

    #[tokio::test]
    async fn get_session_by_id_with_invalid_id_returns_err() {
        let result = get_session_by_id(uuid::Uuid::new_v4()).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_session_by_full_token_with_valid_params_returns_ok() {
        let session = insert_test_session().await;

        let result = get_session_by_full_token(&session.full_token()).await;

        assert!(result.is_ok());

        let returned_session = result.unwrap();

        assert_eq!(returned_session.id, session.id);
        assert_eq!(returned_session.user_id, session.user_id);
    }

    #[tokio::test]
    async fn get_session_by_full_token_with_invalid_token_returns_err() {
        let result = get_session_by_full_token(&fake_name()).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_session_with_valid_params_returns_ok() {
        let application = insert_test_application().await;
        let ip_address = fake_ip_addr();
        let password = fake_password();
        let user = insert_test_user(Some(&password)).await;

        let result = insert_session(
            &application,
            &ip_address,
            SessionParams {
                username_or_email: user.username.to_string(),
                password,
            },
        )
        .await;

        assert!(result.is_ok());

        let session = result.unwrap();

        assert_eq!(session.user_id, user.id);
        assert_eq!(session.application_id, application.id);
        assert_eq!(session.ip_address, ip_address.to_string());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_session_with_invalid_password_returns_err() {
        let application = insert_test_application().await;
        let ip_address = fake_ip_addr();
        let password = fake_password();
        let user = insert_test_user(None).await;

        let result = insert_session(
            &application,
            &ip_address,
            SessionParams {
                username_or_email: user.username.to_string(),
                password,
            },
        )
        .await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn refresh_session_with_recently_created_session_returns_err() {
        let session = insert_test_session().await;

        let result = refresh_session(&session).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn update_session_location_with_valid_params_returns_ok() {
        let session = insert_test_session().await;
        let country_code = fake_country_code();
        let region = fake_name();
        let city = fake_name();

        let result = update_session_location(&session, country_code, &region, &city).await;

        assert!(result.is_ok());

        let returned_session = result.unwrap();

        assert_eq!(returned_session.id, session.id);
        assert_eq!(returned_session.country_code, Some(country_code));
        assert_eq!(returned_session.region, Some(region));
        assert_eq!(returned_session.city, Some(city));
    }
}
