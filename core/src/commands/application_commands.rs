use cached::AsyncRedisCache;
use cached::macros::concurrent_cached;
use chrono::Utc;
use uuid::Uuid;
use validator::Validate;

use crate::config::APPLICATION_CONFIG;
use crate::constants::{CACHE_PREFIX_GET_APPLICATION_BY_FULL_TOKEN, CACHE_PREFIX_GET_APPLICATION_BY_ID};
use crate::enums::ApplicationScope;
use crate::models::Application;
use crate::params::ApplicationParams;

use super::{AsyncRedisCacheExt, OrValidationErrors, ValidatorResult, random_string, redis_cache_store};

pub async fn delete_application(application: &Application<'_>) -> sqlx::Result<bool> {
    let db_pool = crate::db_pool().await;

    sqlx::query!(
        "DELETE FROM applications WHERE id = $1",
        application.id // $1
    )
    .execute(db_pool)
    .await?;

    delete_application_cache(application).await;

    Ok(true)
}
async fn delete_application_cache(application: &Application<'_>) {
    let token = application.token.to_string();

    tokio::join!(
        GET_APPLICATION_BY_ID.cache_delete(CACHE_PREFIX_GET_APPLICATION_BY_ID, &application.id),
        GET_APPLICATION_BY_FULL_TOKEN.cache_delete(CACHE_PREFIX_GET_APPLICATION_BY_FULL_TOKEN, &token),
    );
}

pub async fn deprecate_application<'a>(application: &Application<'_>) -> sqlx::Result<Application<'a>> {
    let db_pool = crate::db_pool().await;

    let deprecated_application = sqlx::query_as!(
        Application,
        r#"UPDATE applications SET deprecated_at = current_timestamp WHERE id = $1 AND deprecated_at IS NULL
        RETURNING
            id,
            name,
            token,
            scopes AS "scopes!: Vec<ApplicationScope>",
            expires_at,
            deprecated_at,
            created_at,
            updated_at"#,
        application.id // $1
    )
    .fetch_one(db_pool)
    .await?;

    delete_application_cache(application).await;

    Ok(deprecated_application)
}
pub async fn get_all_applications<'a>() -> sqlx::Result<Vec<Application<'a>>> {
    let db_pool = crate::db_pool().await;

    sqlx::query_as!(
        Application,
        r#"SELECT
            id,
            name,
            token,
            scopes AS "scopes!: Vec<ApplicationScope>",
            expires_at,
            deprecated_at,
            created_at,
            updated_at
        FROM applications"#
    )
    .fetch_all(db_pool)
    .await
}

#[concurrent_cached(
    map_error = r##"|_| sqlx::Error::RowNotFound"##,
    ty = "AsyncRedisCache<Uuid, Application>",
    create = r##"{ redis_cache_store(CACHE_PREFIX_GET_APPLICATION_BY_ID).await }"##
)]
pub async fn get_application_by_id<'a>(id: Uuid) -> sqlx::Result<Application<'a>> {
    let db_pool = crate::db_pool().await;

    sqlx::query_as!(
        Application,
        r#"SELECT
            id,
            name,
            token,
            scopes AS "scopes!: Vec<ApplicationScope>",
            expires_at,
            deprecated_at,
            created_at,
            updated_at
        FROM applications WHERE id = $1 AND expires_at > current_timestamp LIMIT 1"#,
        id
    )
    .fetch_one(db_pool)
    .await
}

#[concurrent_cached(
    map_error = r##"|_| sqlx::Error::RowNotFound"##,
    convert = r#"{ full_token.to_owned() }"#,
    ty = "AsyncRedisCache<String, Application>",
    create = r##"{ redis_cache_store(CACHE_PREFIX_GET_APPLICATION_BY_FULL_TOKEN).await }"##
)]
pub async fn get_application_by_full_token<'a>(full_token: &str) -> sqlx::Result<Application<'a>> {
    if full_token.is_empty() {
        return Err(sqlx::Error::RowNotFound);
    }

    let mut token_parts = full_token.splitn(2, ':');
    let id = token_parts
        .next()
        .and_then(|id| Uuid::try_parse(id).ok())
        .ok_or_else(|| sqlx::Error::InvalidArgument("full_token".to_owned()))?;
    let token = token_parts
        .next()
        .ok_or_else(|| sqlx::Error::InvalidArgument("full_token".to_owned()))?;

    let db_pool = crate::db_pool().await;

    sqlx::query_as!(
        Application,
        r#"SELECT
            id,
            name,
            token,
            scopes AS "scopes!: Vec<ApplicationScope>",
            expires_at,
            deprecated_at,
            created_at,
            updated_at
        FROM applications WHERE id = $1 AND token = $2 AND expires_at > current_timestamp LIMIT 1"#,
        id,    // $1
        token, // $2
    )
    .fetch_one(db_pool)
    .await
}

pub async fn insert_application<'a>(params: ApplicationParams) -> ValidatorResult<Application<'a>> {
    params.validate()?;

    let db_pool = crate::db_pool().await;

    let name = params.name.trim();
    let token = random_string(APPLICATION_CONFIG.token_length());
    let expires_at = params
        .expires_at
        .map(|date| date.and_time(Utc::now().time()).and_utc())
        .unwrap_or_else(|| Utc::now() + APPLICATION_CONFIG.ttl());

    sqlx::query_as!(
        Application,
        r#"INSERT INTO applications (name, token, scopes, expires_at) VALUES ($1, $2, $3, $4)
        RETURNING
            id,
            name,
            token,
            scopes AS "scopes!: Vec<ApplicationScope>",
            expires_at,
            deprecated_at,
            created_at,
            updated_at"#,
        name,               // $1
        token,              // $2
        params.scopes as _, // $3
        expires_at,         // $4
    )
    .fetch_one(db_pool)
    .await
    .or_validation_errors()
}

pub async fn update_application<'a>(
    application: &Application<'_>,
    params: ApplicationParams,
) -> ValidatorResult<Application<'a>> {
    params.validate()?;

    let db_pool = crate::db_pool().await;

    let name = params.name.trim();
    let expires_at = params
        .expires_at
        .map(|date| date.and_time(Utc::now().time()).and_utc())
        .unwrap_or_else(|| Utc::now() + APPLICATION_CONFIG.ttl());

    let updated_application = sqlx::query_as!(
        Application,
        r#"UPDATE applications SET name = $2, scopes = $3, expires_at = $4 WHERE id = $1
        RETURNING
            id,
            name,
            token,
            scopes AS "scopes!: Vec<ApplicationScope>",
            expires_at,
            deprecated_at,
            created_at,
            updated_at"#,
        application.id,     // $1
        name,               // $2
        params.scopes as _, // $3
        expires_at,         // $4
    )
    .fetch_one(db_pool)
    .await
    .or_validation_errors()?;

    delete_application_cache(application).await;

    Ok(updated_application)
}

#[cfg(test)]
mod tests {
    use crate::test_utils::{fake_name, fake_uuid, insert_test_application};

    use super::*;

    #[tokio::test]
    async fn delete_application_with_valid_params_returns_ok() {
        let application = insert_test_application().await;

        let result = delete_application(&application).await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn deprecate_application_with_valid_params_returns_ok() {
        let application = insert_test_application().await;

        let result = deprecate_application(&application).await;

        assert!(result.is_ok());

        let deprecated_application = result.unwrap();

        assert!(deprecated_application.deprecated_at.is_some());
    }

    #[tokio::test]
    async fn get_all_applications_returns_ok() {
        insert_test_application().await;

        let result = get_all_applications().await;

        assert!(result.is_ok());

        let applications = result.unwrap();

        assert!(!applications.is_empty());
    }

    #[tokio::test]
    async fn get_application_by_id_with_valid_params_returns_ok() {
        let application = insert_test_application().await;

        let result = get_application_by_id(application.id).await;

        assert!(result.is_ok());

        let returned_application = result.unwrap();

        assert_eq!(returned_application.id, application.id);
        assert_eq!(returned_application.name, application.name);
    }

    #[tokio::test]
    async fn get_application_by_id_with_invalid_id_returns_err() {
        let result = get_application_by_id(fake_uuid()).await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn get_application_by_full_token_with_valid_params_returns_ok() {
        let application = insert_test_application().await;

        let result = get_application_by_full_token(&application.full_token()).await;

        assert!(result.is_ok());

        let returned_application = result.unwrap();

        assert_eq!(returned_application.id, application.id);
        assert_eq!(returned_application.name, application.name);
    }

    #[tokio::test]
    async fn get_application_by_full_token_with_invalid_token_returns_err() {
        let result = get_application_by_full_token(&fake_name()).await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn insert_application_with_valid_params_returns_ok() {
        let name = fake_name();

        let result = insert_application(ApplicationParams {
            name: name.clone(),
            scopes: vec![],
            expires_at: None,
        })
        .await;

        assert!(result.is_ok());

        let application = result.unwrap();

        assert_eq!(application.name, name);
    }

    #[tokio::test]
    async fn insert_application_with_empty_name_returns_err() {
        let result = insert_application(ApplicationParams {
            name: String::new(),
            scopes: vec![],
            expires_at: None,
        })
        .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn update_application_with_valid_params_returns_ok() {
        let application = insert_test_application().await;

        let name = fake_name();

        let result = update_application(
            &application,
            ApplicationParams {
                name: name.clone(),
                scopes: vec![],
                expires_at: None,
            },
        )
        .await;

        assert!(result.is_ok());

        let updated_application = result.unwrap();

        assert_eq!(updated_application.id, application.id);
        assert_eq!(updated_application.name, name);
    }

    #[tokio::test]
    async fn uopdate_application_with_already_existing_name_returns_err() {
        let application = insert_test_application().await;
        let application_2 = insert_test_application().await;

        let result = update_application(
            &application,
            ApplicationParams {
                name: application_2.name.to_string(),
                scopes: vec![],
                expires_at: None,
            },
        )
        .await;

        assert!(result.is_err());
    }
}
