use cached::AsyncRedisCache;
use cached::macros::concurrent_cached;
use jwt_simple::prelude::{A256KWKey, Clock, HS256Key, JWEToken, JWTClaims, NoCustomClaims, Token};
use serde::de::DeserializeOwned;
use time::OffsetDateTime;
use uuid::Uuid;
use validator::{Validate, ValidationErrors};

use crate::constants::*;
use crate::models::Application;
use crate::params::ApplicationParams;

use super::{AsyncRedisCacheExt, OrSQLxError, OrValidationErrors, ValidatorResult, redis_cache_store};

async fn decode_application_encrypted_token<'a, T>(
    application: &Application<'a>,
    token: &str,
) -> anyhow::Result<JWTClaims<T>>
where
    T: DeserializeOwned,
{
    application.jwe_decrypt::<T>(token)
}

#[concurrent_cached(
    map_error = r##"|_| anyhow::anyhow!("Invalid token")"##,
    convert = r#"{ format!("{}:{}", application.id, token.to_owned()) }"#,
    ty = "AsyncRedisCache<String, JWTClaims<NoCustomClaims>>",
    create = r##"{ redis_cache_store(CACHE_PREFIX_DECODE_APPLICATION_TOKEN).await }"##
)]
async fn decode_application_token<'a>(
    application: &Application<'a>,
    token: &str,
) -> anyhow::Result<JWTClaims<NoCustomClaims>> {
    application.jwt_verify::<NoCustomClaims>(token)
}

#[concurrent_cached(
    map_error = r##"|_| anyhow::anyhow!("Invalid token")"##,
    convert = r#"{ token.to_owned() }"#,
    ty = "AsyncRedisCache<String, Uuid>",
    create = r##"{ redis_cache_store(CACHE_PREFIX_EXTRACT_APPLICATION_ID_FROM_ENCRYPTED_TOKEN).await }"##
)]
async fn extract_application_id_from_encrypted_token(token: &str) -> anyhow::Result<Uuid> {
    if token.is_empty() {
        return Err(anyhow::anyhow!("Invalid token"));
    }

    let metadata = JWEToken::decode_metadata(token)?;
    let id = metadata
        .key_id()
        .ok_or_else(|| anyhow::anyhow!("Invalid token"))?
        .parse::<Uuid>()?;

    Ok(id)
}

#[concurrent_cached(
    map_error = r##"|_| anyhow::anyhow!("Invalid token")"##,
    convert = r#"{ token.to_owned() }"#,
    ty = "AsyncRedisCache<String, Uuid>",
    create = r##"{ redis_cache_store(CACHE_PREFIX_EXTRACT_APPLICATION_ID_FROM_TOKEN).await }"##
)]
async fn extract_application_id_from_token(token: &str) -> anyhow::Result<Uuid> {
    if token.is_empty() {
        return Err(anyhow::anyhow!("Invalid token"));
    }

    let metadata = Token::decode_metadata(token)?;
    let id = metadata
        .key_id()
        .ok_or_else(|| anyhow::anyhow!("Invalid token"))?
        .parse::<Uuid>()?;

    Ok(id)
}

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
    GET_APPLICATION_BY_ID
        .cache_delete(CACHE_PREFIX_GET_APPLICATION_BY_ID, &application.id)
        .await;
}

pub async fn get_all_applications<'a>() -> sqlx::Result<Vec<Application<'a>>> {
    let db_pool = crate::db_pool().await;

    sqlx::query_as!(Application, "SELECT * FROM applications")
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

    sqlx::query_as!(Application, "SELECT * FROM applications WHERE id = $1 LIMIT 1", id)
        .fetch_one(db_pool)
        .await
}

pub async fn get_application_by_encrypted_token<'a, T>(token: &str) -> sqlx::Result<(Application<'a>, T)>
where
    T: DeserializeOwned,
{
    let id = extract_application_id_from_encrypted_token(token)
        .await
        .or_invalid_argument("token")?;
    let application = get_application_by_id(id).await?;

    let claims = decode_application_encrypted_token::<T>(&application, token)
        .await
        .or_invalid_argument("token")?;

    let expires_at = claims.expires_at.or_invalid_argument("token")?;

    if expires_at < Clock::now_since_epoch() - JWT_TOKEN_TIME_TOLERANCE {
        return Err(sqlx::Error::RowNotFound);
    }

    Ok((application, claims.custom))
}

pub async fn get_application_by_token<'a>(token: &str) -> sqlx::Result<Application<'a>> {
    let id = extract_application_id_from_token(token)
        .await
        .or_invalid_argument("token")?;
    let application = get_application_by_id(id).await?;

    let claims = decode_application_token(&application, token)
        .await
        .or_invalid_argument("token")?;

    let expires_at = claims.expires_at.or_invalid_argument("token")?;

    if expires_at < Clock::now_since_epoch() - JWT_TOKEN_TIME_TOLERANCE {
        return Err(sqlx::Error::RowNotFound);
    }

    Ok(application)
}

pub async fn insert_application<'a>(params: ApplicationParams) -> ValidatorResult<Application<'a>> {
    params.validate()?;

    let db_pool = crate::db_pool().await;

    let name = params.name.trim();
    let jwe_secret = A256KWKey::generate().to_bytes();
    let jwt_secret = HS256Key::generate().to_bytes();

    sqlx::query_as!(
        Application,
        "INSERT INTO applications (name, jwe_secret, jwt_secret) VALUES ($1, $2, $3) RETURNING *",
        name,       // $1
        jwe_secret, // $2
        jwt_secret, // $3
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

    let name = params.name.trim();

    if application.name == name && application.is_deprecated() == params.deprecate {
        return Err(ValidationErrors::new());
    }

    let db_pool = crate::db_pool().await;

    let deprecated_at = if params.deprecate {
        Some(application.deprecated_at.unwrap_or_else(OffsetDateTime::now_utc))
    } else {
        None
    };

    let updated_application = sqlx::query_as!(
        Application,
        "UPDATE applications SET name = $2, deprecated_at = $3 WHERE id = $1 RETURNING *",
        application.id, // $1
        name,           // $2
        deprecated_at,  // $3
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
    async fn get_application_by_token_with_valid_params_returns_ok() {
        let application = insert_test_application().await;

        let jwt_result = application.jwt_authenticate(NoCustomClaims {});

        assert!(jwt_result.is_ok());

        let token = jwt_result.unwrap();

        let result = get_application_by_token(&token).await;

        assert!(result.is_ok());

        let returned_application = result.unwrap();

        assert_eq!(returned_application.id, application.id);
        assert_eq!(returned_application.name, application.name);
    }

    #[tokio::test]
    async fn get_application_by_token_with_invalid_token_returns_err() {
        let result = get_application_by_token(&fake_name()).await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn insert_application_with_valid_params_returns_ok() {
        let name = fake_name();

        let result = insert_application(ApplicationParams {
            name: name.clone(),
            deprecate: false,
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
            deprecate: false,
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
                deprecate: false,
            },
        )
        .await;

        assert!(result.is_ok());

        let updated_application = result.unwrap();

        assert_eq!(updated_application.id, application.id);
        assert_eq!(updated_application.name, name);
    }

    #[tokio::test]
    async fn update_application_with_already_existing_name_returns_err() {
        let application = insert_test_application().await;
        let application_2 = insert_test_application().await;

        let result = update_application(
            &application,
            ApplicationParams {
                name: application_2.name.to_string(),
                deprecate: false,
            },
        )
        .await;

        assert!(result.is_err());
    }
}
