use cached::AsyncRedisCache;
use cached::macros::concurrent_cached;
use jwt_simple::prelude::{A256KWKey, Clock, HS256Key, JWEToken, JWTClaims, NoCustomClaims, Token};
use serde::de::DeserializeOwned;
use sqlx::types::Json;
use time::OffsetDateTime;
use uuid::Uuid;
use validator::{Validate, ValidationErrors};

use crate::constants::*;
use crate::models::{FileApplication, FileApplicationAcceptedFile, FileApplicationAcceptedFiles, FileNode};
use crate::params::FileApplicationParams;

use super::{AsyncRedisCacheExt, OrSQLxError, OrValidationErrors, ValidatorResult, redis_cache_store};

async fn decode_file_application_encrypted_token<'a, T>(
    file_application: &FileApplication<'a>,
    token: &str,
) -> anyhow::Result<JWTClaims<T>>
where
    T: DeserializeOwned,
{
    file_application.jwe_decrypt::<T>(token)
}

#[concurrent_cached(
    map_error = r##"|_| anyhow::anyhow!("Invalid token")"##,
    convert = r#"{ format!("{}:{}", file_application.id, token.to_owned()) }"#,
    ty = "AsyncRedisCache<String, JWTClaims<NoCustomClaims>>",
    create = r##"{ redis_cache_store(CACHE_PREFIX_DECODE_FILE_APPLICATION_TOKEN).await }"##
)]
async fn decode_file_application_token<'a>(
    file_application: &FileApplication<'a>,
    token: &str,
) -> anyhow::Result<JWTClaims<NoCustomClaims>> {
    file_application.jwt_verify::<NoCustomClaims>(token)
}

#[concurrent_cached(
    map_error = r##"|_| anyhow::anyhow!("Invalid token")"##,
    convert = r#"{ token.to_owned() }"#,
    ty = "AsyncRedisCache<String, Uuid>",
    create = r##"{ redis_cache_store(CACHE_PREFIX_EXTRACT_FILE_APPLICATION_ID_FROM_ENCRYPTED_TOKEN).await }"##
)]
async fn extract_file_application_id_from_encrypted_token(token: &str) -> anyhow::Result<Uuid> {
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
    create = r##"{ redis_cache_store(CACHE_PREFIX_EXTRACT_FILE_APPLICATION_ID_FROM_TOKEN).await }"##
)]
async fn extract_file_application_id_from_token(token: &str) -> anyhow::Result<Uuid> {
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

pub async fn delete_file_application(file_application: &FileApplication<'_>) -> sqlx::Result<bool> {
    let db_pool = crate::db_pool().await;

    sqlx::query!(
        "DELETE FROM file_applications WHERE id = $1",
        file_application.id // $1
    )
    .execute(db_pool)
    .await?;

    delete_file_application_cache(file_application).await;

    Ok(true)
}
async fn delete_file_application_cache(file_application: &FileApplication<'_>) {
    GET_FILE_APPLICATION_BY_ID
        .cache_delete(CACHE_PREFIX_GET_FILE_APPLICATION_BY_ID, &file_application.id)
        .await;
}

pub async fn get_file_applications<'a>(
    file_node: Option<&FileNode<'_>>,
    can_create: Option<bool>,
    can_update: Option<bool>,
) -> sqlx::Result<Vec<FileApplication<'a>>> {
    let (extension, file_type) = if let Some(file_node) = file_node {
        tokio::try_join!(file_node.extension(), file_node.blob_file_type())?
    } else {
        (None, None)
    };

    let db_pool = crate::db_pool().await;

    sqlx::query_as!(
        FileApplication,
        r#"SELECT
            id,
            name,
            url,
            accepted_files AS "accepted_files!: FileApplicationAcceptedFiles",
            can_create,
            can_update,
            jwe_secret,
            jwt_secret,
            deprecated_at,
            created_at,
            updated_at
    FROM file_applications
    WHERE
        (
            $1::text IS NULL OR $2::blob_file_type IS NULL
            OR accepted_files @@ '$[*] ? (@.extensions[*] ? (@ == $1).file_type == $2)'
        ) AND ($3::bool IS NULL OR can_create = $3) AND ($4::bool IS NULL OR can_update = $4)"#,
        extension,      // $1
        file_type as _, // $2
        can_create,     // $3
        can_update,     // $4
    )
    .fetch_all(db_pool)
    .await
}

#[concurrent_cached(
    map_error = r##"|_| sqlx::Error::RowNotFound"##,
    ty = "AsyncRedisCache<Uuid, FileApplication>",
    create = r##"{ redis_cache_store(CACHE_PREFIX_GET_FILE_APPLICATION_BY_ID).await }"##
)]
pub async fn get_file_application_by_id<'a>(id: Uuid) -> sqlx::Result<FileApplication<'a>> {
    let db_pool = crate::db_pool().await;

    sqlx::query_as!(
        FileApplication,
        r#"SELECT
            id,
            name,
            url,
            accepted_files AS "accepted_files!: FileApplicationAcceptedFiles",
            can_create,
            can_update,
            jwe_secret,
            jwt_secret,
            deprecated_at,
            created_at,
            updated_at
        FROM file_applications WHERE id = $1 LIMIT 1"#,
        id
    )
    .fetch_one(db_pool)
    .await
}

pub async fn get_file_application_by_encrypted_token<'a, T>(token: &str) -> sqlx::Result<(FileApplication<'a>, T)>
where
    T: DeserializeOwned,
{
    let id = extract_file_application_id_from_encrypted_token(token)
        .await
        .or_invalid_argument("token")?;
    let application = get_file_application_by_id(id).await?;

    let claims = decode_file_application_encrypted_token::<T>(&application, token)
        .await
        .or_invalid_argument("token")?;

    let expires_at = claims.expires_at.or_invalid_argument("token")?;

    if expires_at < Clock::now_since_epoch() - JWT_TOKEN_TIME_TOLERANCE {
        return Err(sqlx::Error::RowNotFound);
    }

    Ok((application, claims.custom))
}

pub async fn get_file_application_by_token<'a>(token: &str) -> sqlx::Result<FileApplication<'a>> {
    let id = extract_file_application_id_from_token(token)
        .await
        .or_invalid_argument("token")?;
    let application = get_file_application_by_id(id).await?;

    let claims = decode_file_application_token(&application, token)
        .await
        .or_invalid_argument("token")?;

    let expires_at = claims.expires_at.or_invalid_argument("token")?;

    if expires_at < Clock::now_since_epoch() - JWT_TOKEN_TIME_TOLERANCE {
        return Err(sqlx::Error::RowNotFound);
    }

    Ok(application)
}

pub async fn insert_file_application<'a>(params: FileApplicationParams) -> ValidatorResult<FileApplication<'a>> {
    params.validate()?;

    let db_pool = crate::db_pool().await;

    let name = params.name.trim();
    let accepted_files = Json(
        params
            .accepted_files
            .iter()
            .map(|acceped_file| acceped_file.into())
            .collect::<Vec<FileApplicationAcceptedFile<'_>>>(),
    );
    let jwe_secret = A256KWKey::generate().to_bytes();
    let jwt_secret = HS256Key::generate().to_bytes();

    sqlx::query_as!(
        FileApplication,
        r#"INSERT INTO file_applications (name, url, accepted_files, can_create, can_update, jwe_secret, jwt_secret)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING
            id,
            name,
            url,
            accepted_files AS "accepted_files!: FileApplicationAcceptedFiles",
            can_create,
            can_update,
            jwe_secret,
            jwt_secret,
            deprecated_at,
            created_at,
            updated_at"#,
        name,                   // $1
        params.url.to_string(), // $2
        accepted_files as _,    // $3
        params.can_create,      // $4
        params.can_update,      // $5
        jwe_secret,             // $6
        jwt_secret,             // $7
    )
    .fetch_one(db_pool)
    .await
    .or_validation_errors()
}

pub async fn update_file_application<'a>(
    file_application: &FileApplication<'_>,
    params: FileApplicationParams,
) -> ValidatorResult<FileApplication<'a>> {
    params.validate()?;

    let name = params.name.trim();
    let accepted_files = Json(
        params
            .accepted_files
            .iter()
            .map(|acceped_file| acceped_file.into())
            .collect::<Vec<FileApplicationAcceptedFile<'_>>>(),
    );

    if file_application.name == name
        && file_application.accepted_files == accepted_files
        && file_application.can_create == params.can_create
        && file_application.can_update == params.can_update
        && file_application.is_deprecated() == params.deprecate
    {
        return Err(ValidationErrors::new());
    }

    let db_pool = crate::db_pool().await;

    let deprecated_at = if params.deprecate {
        Some(file_application.deprecated_at.unwrap_or_else(OffsetDateTime::now_utc))
    } else {
        None
    };

    let updated_file_application = sqlx::query_as!(
        FileApplication,
        r#"UPDATE file_applications
        SET name = $2, url = $3, accepted_files = $4, can_create = $5, can_update = $6, deprecated_at = $7
        WHERE id = $1
        RETURNING
            id,
            name,
            url,
            accepted_files AS "accepted_files!: FileApplicationAcceptedFiles",
            can_create,
            can_update,
            jwe_secret,
            jwt_secret,
            deprecated_at,
            created_at,
            updated_at"#,
        file_application.id,    // $1
        name,                   // $2
        params.url.to_string(), // $3
        accepted_files as _,    // $4
        params.can_create,      // $5
        params.can_update,      // $6
        deprecated_at,          // $7
    )
    .fetch_one(db_pool)
    .await
    .or_validation_errors()?;

    delete_file_application_cache(file_application).await;

    Ok(updated_file_application)
}

#[cfg(test)]
mod tests {
    use crate::enums::BlobFileType;
    use crate::params::FileApplicationAcceptedFileParams;
    use crate::test_utils::{fake_name, fake_url, fake_uuid, insert_test_file_application};

    use super::*;

    #[tokio::test]
    async fn delete_file_application_with_valid_params_returns_ok() {
        let file_application = insert_test_file_application().await;

        let result = delete_file_application(&file_application).await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn get_file_applications_returns_ok() {
        insert_test_file_application().await;

        let result = get_file_applications(None, None, None).await;

        assert!(result.is_ok());

        let file_applications = result.unwrap();

        assert!(!file_applications.is_empty());
    }

    #[tokio::test]
    async fn get_file_application_by_id_with_valid_params_returns_ok() {
        let file_application = insert_test_file_application().await;

        let result = get_file_application_by_id(file_application.id).await;

        assert!(result.is_ok());

        let returned_file_application = result.unwrap();

        assert_eq!(returned_file_application.id, file_application.id);
        assert_eq!(returned_file_application.name, file_application.name);
    }

    #[tokio::test]
    async fn get_file_application_by_id_with_invalid_id_returns_err() {
        let result = get_file_application_by_id(fake_uuid()).await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn get_file_application_by_encrypted_token_with_valid_params_returns_ok() {
        let file_application = insert_test_file_application().await;

        let jwe_result = file_application.jwe_encrypt(NoCustomClaims {});

        assert!(jwe_result.is_ok());

        let token = jwe_result.unwrap();

        let result = get_file_application_by_encrypted_token::<NoCustomClaims>(&token).await;

        assert!(result.is_ok());

        let (returned_file_application, _) = result.unwrap();

        assert_eq!(returned_file_application.id, file_application.id);
        assert_eq!(returned_file_application.name, file_application.name);
    }

    #[tokio::test]
    async fn get_file_application_by_encryoted_token_with_invalid_token_returns_err() {
        let result = get_file_application_by_encrypted_token::<NoCustomClaims>(&fake_name()).await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn get_file_application_by_token_with_valid_params_returns_ok() {
        let file_application = insert_test_file_application().await;

        let jwt_result = file_application.jwt_authenticate(NoCustomClaims {});

        assert!(jwt_result.is_ok());

        let token = jwt_result.unwrap();

        let result = get_file_application_by_token(&token).await;

        assert!(result.is_ok());

        let returned_file_application = result.unwrap();

        assert_eq!(returned_file_application.id, file_application.id);
        assert_eq!(returned_file_application.name, file_application.name);
    }

    #[tokio::test]
    async fn get_file_application_by_token_with_invalid_token_returns_err() {
        let result = get_file_application_by_token(&fake_name()).await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn insert_file_application_with_valid_params_returns_ok() {
        let name = fake_name();
        let url = fake_url();

        let result = insert_file_application(FileApplicationParams {
            name: name.clone(),
            url,
            accepted_files: vec![FileApplicationAcceptedFileParams {
                extensions: vec!["jpg".to_owned(), "jpeg".to_owned()],
                file_type: BlobFileType::ImageJpeg,
            }],
            can_create: false,
            can_update: false,
            deprecate: false,
        })
        .await;

        assert!(result.is_ok());

        let file_application = result.unwrap();

        assert_eq!(file_application.name, name);
    }

    #[tokio::test]
    async fn insert_file_application_with_empty_name_returns_err() {
        let result = insert_file_application(FileApplicationParams {
            name: String::new(),
            url: fake_url(),
            accepted_files: vec![FileApplicationAcceptedFileParams {
                extensions: vec!["jpg".to_owned(), "jpeg".to_owned()],
                file_type: BlobFileType::ImageJpeg,
            }],
            can_create: false,
            can_update: false,
            deprecate: false,
        })
        .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn update_file_application_with_valid_params_returns_ok() {
        let file_application = insert_test_file_application().await;

        let name = fake_name();
        let url = fake_url();

        let result = update_file_application(
            &file_application,
            FileApplicationParams {
                name: name.clone(),
                url,
                accepted_files: vec![FileApplicationAcceptedFileParams {
                    extensions: vec!["jpg".to_owned(), "jpeg".to_owned()],
                    file_type: BlobFileType::ImageJpeg,
                }],
                can_create: false,
                can_update: false,
                deprecate: false,
            },
        )
        .await;

        assert!(result.is_ok());

        let updated_file_application = result.unwrap();

        assert_eq!(updated_file_application.id, file_application.id);
        assert_eq!(updated_file_application.name, name);
    }

    #[tokio::test]
    async fn update_file_application_with_already_existing_name_returns_err() {
        let file_application = insert_test_file_application().await;
        let file_application_2 = insert_test_file_application().await;

        let result = update_file_application(
            &file_application,
            FileApplicationParams {
                name: file_application_2.name.to_string(),
                url: fake_url(),
                accepted_files: vec![FileApplicationAcceptedFileParams {
                    extensions: vec!["jpg".to_owned(), "jpeg".to_owned()],
                    file_type: BlobFileType::ImageJpeg,
                }],
                can_create: false,
                can_update: false,
                deprecate: false,
            },
        )
        .await;

        assert!(result.is_err());
    }
}
