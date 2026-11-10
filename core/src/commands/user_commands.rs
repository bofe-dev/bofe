use bytesize::ByteSize;
use cached::AsyncRedisCache;
use cached::macros::concurrent_cached;
use uuid::Uuid;
use validator::Validate;

use crate::commands::ValidatorResult;
use crate::constants::*;
use crate::enums::{CountryCode, LanguageCode};
use crate::models::User;
use crate::params::UserParams;

use super::{AsyncRedisCacheExt, OrValidationErrors, encrypt_password, redis_cache_store};

pub(crate) async fn authenticate_user<'a>(username_or_email: &str, password: &str) -> sqlx::Result<User<'a>> {
    let user = get_user_by_username_or_email(username_or_email).await?;

    if user.verify_password(password) {
        Ok(user)
    } else {
        Err(sqlx::Error::RowNotFound)
    }
}

#[concurrent_cached(
    map_error = r##"|_| sqlx::Error::RowNotFound"##,
    convert = r#"{ user.id }"#,
    ty = "AsyncRedisCache<Uuid, ByteSize>",
    create = r##"{ redis_cache_store(CACHE_PREFIX_GET_USER_USED_SPACE).await }"##
)]
pub(crate) async fn get_user_used_space(user: &User<'_>) -> sqlx::Result<ByteSize> {
    let db_pool = crate::db_pool().await;

    sqlx::query_scalar!(
        r#"SELECT COALESCE(SUM(blobs.size_bytes), 0)::BIGINT AS "used_space!"
        FROM file_nodes
        JOIN blobs ON blobs.id = file_nodes.blob_id
        WHERE file_nodes.user_id = $1"#,
        user.id // $1
    )
    .fetch_one(db_pool)
    .await
    .map(|used_space| ByteSize(used_space as u64))
}

pub(crate) async fn delete_user_cache(user: &User<'_>) {
    let username = user.username.to_lowercase();
    let email = user.email.to_lowercase();

    tokio::join!(
        GET_USER_BY_ID.cache_delete(CACHE_PREFIX_GET_USER_BY_ID, &user.id),
        GET_USER_BY_USERNAME.cache_delete(CACHE_PREFIX_GET_USER_BY_USERNAME, &username),
        GET_USER_ID_BY_EMAIL.cache_delete(CACHE_PREFIX_GET_USER_ID_BY_EMAIL, &email),
        GET_USER_ID_BY_USERNAME.cache_delete(CACHE_PREFIX_GET_USER_ID_BY_USERNAME, &username),
        GET_USER_BY_USERNAME_OR_EMAIL.cache_delete(CACHE_PREFIX_GET_USER_BY_USERNAME_OR_EMAIL, &username),
        GET_USER_BY_USERNAME_OR_EMAIL.cache_delete(CACHE_PREFIX_GET_USER_BY_USERNAME_OR_EMAIL, &email),
    );
}

pub(crate) async fn delete_user_space_cache(user_id: Uuid) {
    GET_USER_USED_SPACE
        .cache_delete(CACHE_PREFIX_GET_USER_USED_SPACE, &user_id)
        .await;
}

pub async fn disable_user<'a>(user: &User<'_>) -> sqlx::Result<User<'a>> {
    let db_pool = crate::db_pool().await;

    let disabled_user = sqlx::query_as!(
        User,
        r#"UPDATE users SET disabled_at = current_timestamp WHERE id = $1 AND disabled_at IS NULL RETURNING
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
            disabled_at,
            created_at,
            updated_at"#,
        user.id // $1
    )
    .fetch_one(db_pool)
    .await?;

    delete_user_cache(user).await;

    Ok(disabled_user)
}

#[concurrent_cached(
    map_error = r##"|_| sqlx::Error::RowNotFound"##,
    ty = "AsyncRedisCache<Uuid, User>",
    create = r##"{ redis_cache_store(CACHE_PREFIX_GET_USER_BY_ID).await }"##
)]
pub async fn get_user_by_id<'a>(id: Uuid) -> sqlx::Result<User<'a>> {
    let db_pool = crate::db_pool().await;

    sqlx::query_as!(
        User,
        r#"SELECT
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
            disabled_at,
            created_at,
            updated_at
        FROM users
        WHERE disabled_at IS NULL AND id = $1 LIMIT 1"#,
        id
    )
    .fetch_one(db_pool)
    .await
}

#[concurrent_cached(
    map_error = r##"|_| sqlx::Error::RowNotFound"##,
    convert = r#"{ username.to_lowercase() }"#,
    ty = "AsyncRedisCache<String, User>",
    create = r##"{ redis_cache_store(CACHE_PREFIX_GET_USER_BY_USERNAME).await }"##
)]
pub async fn get_user_by_username<'a>(username: &str) -> sqlx::Result<User<'a>> {
    if username.is_empty() {
        return Err(sqlx::Error::RowNotFound);
    }

    let db_pool = crate::db_pool().await;

    sqlx::query_as!(
        User,
        r#"SELECT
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
            disabled_at,
            created_at,
            updated_at
        FROM users WHERE disabled_at IS NULL AND LOWER(username) = LOWER($1) LIMIT 1"#,
        username
    )
    .fetch_one(db_pool)
    .await
}

#[concurrent_cached(
    map_error = r##"|_| sqlx::Error::RowNotFound"##,
    convert = r#"{ username_or_email.to_lowercase() }"#,
    ty = "AsyncRedisCache<String, User>",
    create = r##"{ redis_cache_store(CACHE_PREFIX_GET_USER_BY_USERNAME_OR_EMAIL).await }"##
)]
pub(crate) async fn get_user_by_username_or_email<'a>(username_or_email: &str) -> sqlx::Result<User<'a>> {
    if username_or_email.is_empty() {
        return Err(sqlx::Error::RowNotFound);
    }

    let db_pool = crate::db_pool().await;

    sqlx::query_as!(
        User,
        r#"SELECT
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
            disabled_at,
            created_at,
            updated_at
        FROM users
        WHERE disabled_at IS NULL AND (LOWER(username) = $1 OR (email_verified_at IS NOT NULL AND LOWER(email) = $1))
        LIMIT 1"#,
        username_or_email.to_lowercase()
    )
    .fetch_one(db_pool)
    .await
}

#[concurrent_cached(
    map_error = r##"|_| sqlx::Error::RowNotFound"##,
    convert = r#"{ email.to_lowercase() }"#,
    ty = "AsyncRedisCache<String, Uuid>",
    create = r##"{ redis_cache_store(CACHE_PREFIX_GET_USER_ID_BY_EMAIL).await }"##
)]
async fn get_user_id_by_email(email: &str) -> sqlx::Result<Uuid> {
    if email.is_empty() {
        return Err(sqlx::Error::InvalidArgument("email".to_owned()));
    }

    let db_pool = crate::db_pool().await;

    sqlx::query!(
        r#"SELECT id AS "id!" FROM users WHERE LOWER(email) = LOWER($1) LIMIT 1"#,
        email // $1
    )
    .fetch_one(db_pool)
    .await
    .map(|record| record.id)
}

#[concurrent_cached(
    map_error = r##"|_| sqlx::Error::RowNotFound"##,
    convert = r#"{ username.to_lowercase() }"#,
    ty = "AsyncRedisCache<String, Uuid>",
    create = r##"{ redis_cache_store(CACHE_PREFIX_GET_USER_ID_BY_USERNAME).await }"##
)]
async fn get_user_id_by_username(username: &str) -> sqlx::Result<Uuid> {
    if username.is_empty() {
        return Err(sqlx::Error::InvalidArgument("username".to_owned()));
    }

    let db_pool = crate::db_pool().await;

    sqlx::query!(
        r#"SELECT id AS "id!" FROM users WHERE LOWER(username) = LOWER($1) LIMIT 1"#,
        username // $1
    )
    .fetch_one(db_pool)
    .await
    .map(|record| record.id)
}

pub(crate) async fn insert_user<'a>(params: UserParams) -> ValidatorResult<User<'a>> {
    params.validate()?;

    let db_pool = crate::db_pool().await;
    let display_name = params.full_name.split(' ').next().unwrap();
    let encrypted_password = encrypt_password(&params.password);

    let user = sqlx::query_as!(
        User,
        r#"INSERT INTO users (
            username,
            email,
            encrypted_password,
            display_name,
            full_name,
            birthdate,
            language_code,
            country_code
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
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
            disabled_at,
            created_at,
            updated_at"#,
        params.username,             // $1
        params.email.to_lowercase(), // $2
        encrypted_password,          // $3
        display_name,                // $4
        params.full_name,            // $5
        params.birthdate,            // $6
        params.language_code as _,   // $7
        params.country_code as _,    // $8
    )
    .fetch_one(db_pool)
    .await
    .or_validation_errors()?;

    crate::jobs_storage().await.push_new_user(&user).await;

    Ok(user)
}

pub(crate) async fn user_email_exists(email: &str) -> bool {
    get_user_id_by_email(email).await.is_ok()
}

pub(crate) async fn user_username_exists(username: &str) -> bool {
    get_user_id_by_username(username).await.is_ok()
}

#[cfg(test)]
mod tests {
    use rand::seq::IndexedRandom;

    use crate::commands::set_user_email_verified;
    use crate::test_utils::*;

    use super::*;

    #[tokio::test(flavor = "multi_thread")]
    async fn get_user_used_space_without_files_returns_zero() {
        let user = insert_test_user(None).await;

        let used_space = get_user_used_space(&user).await.unwrap();

        assert_eq!(used_space, ByteSize(0));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_user_used_space_with_files_returns_sum_of_blob_sizes() {
        let user = insert_test_user(None).await;
        let first_file = insert_test_file(Some(&user)).await;
        let first_blob = first_file.blob().await.unwrap().unwrap();
        let second_file = insert_test_file(Some(&user)).await;
        let second_blob = second_file.blob().await.unwrap().unwrap();

        let used_space = get_user_used_space(&user).await.unwrap();

        assert_eq!(
            used_space,
            ByteSize((first_blob.size_bytes + second_blob.size_bytes) as u64)
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn authenticate_user_with_valid_params_returns_ok() {
        let password = fake_password();
        let user = insert_test_user(Some(&password)).await;

        let result = authenticate_user(&user.username, &password).await;

        assert!(result.is_ok());

        let authenticated_user = result.unwrap();

        assert_eq!(authenticated_user.id, user.id);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn authenticate_user_with_invalid_password_returns_err() {
        let password = fake_password();
        let user = insert_test_user(None).await;

        let result = authenticate_user(&user.username, &password).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_user_by_id_with_valid_params_returns_ok() {
        let user = insert_test_user(None).await;

        let result = get_user_by_id(user.id).await;

        assert!(result.is_ok());

        let returned_user = result.unwrap();

        assert_eq!(returned_user.id, user.id);
        assert_eq!(returned_user.username, user.username);
    }

    #[tokio::test]
    async fn get_user_by_id_with_invalid_id_returns_err() {
        let result = get_user_by_id(fake_uuid()).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_user_by_username_or_email_with_valid_username_returns_ok() {
        let user = insert_test_user(None).await;

        let result = get_user_by_username_or_email(&user.username).await;

        assert!(result.is_ok());

        let returned_user = result.unwrap();

        assert_eq!(returned_user.id, user.id);
        assert_eq!(returned_user.username, user.username);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_user_by_username_or_email_with_valid_email_returns_ok() {
        let user = insert_test_user(None).await;

        let _ = set_user_email_verified(&user).await;

        let result = get_user_by_username_or_email(&user.email).await;

        assert!(result.is_ok());

        let returned_user = result.unwrap();

        assert_eq!(returned_user.id, user.id);
        assert_eq!(returned_user.email, user.email);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_user_by_username_or_email_with_unverified_email_returns_ok() {
        let user = insert_test_user(None).await;

        let result = get_user_by_username_or_email(&user.email).await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn get_user_by_username_or_email_with_invalid_username_or_email_returns_err() {
        let username_or_email = [fake_username(), fake_email()]
            .choose(&mut rand::rng())
            .unwrap()
            .clone();

        let result = get_user_by_username_or_email(&username_or_email).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_user_by_username_with_valid_params_returns_ok() {
        let user = insert_test_user(None).await;

        let result = get_user_by_username(&user.username).await;

        assert!(result.is_ok());

        let returned_user = result.unwrap();

        assert_eq!(returned_user.id, user.id);
        assert_eq!(returned_user.username, user.username);
    }

    #[tokio::test]
    async fn get_user_by_username_with_invalid_username_returns_err() {
        let result = get_user_by_username(&fake_username()).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_user_with_valid_params_returns_ok() {
        let username = fake_username();
        let email = fake_email();
        let password = fake_password();
        let full_name = fake_name();
        let birthdate = fake_birthdate();
        let language_code = fake_language_code();
        let country_code = fake_country_code();

        let result = insert_user(UserParams {
            username: username.clone(),
            email: email.clone(),
            password,
            full_name: full_name.clone(),
            birthdate,
            language_code,
            country_code,
        })
        .await;

        assert!(result.is_ok());

        let user = result.unwrap();

        assert_eq!(user.username, username);
        assert_eq!(user.email, email);
        assert_eq!(user.full_name, full_name);
        assert_eq!(user.birthdate, birthdate);
        assert_eq!(user.language_code, language_code);
        assert_eq!(user.country_code, country_code);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_user_with_empty_params_returns_err() {
        let birthdate = fake_birthdate();
        let language_code = fake_language_code();
        let country_code = fake_country_code();

        let result = insert_user(UserParams {
            username: String::new(),
            email: String::new(),
            password: String::new(),
            full_name: String::new(),
            birthdate,
            language_code,
            country_code,
        })
        .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn user_email_exists_with_unused_email_returns_false() {
        let email = fake_email();

        let is_used = user_email_exists(&email).await;

        assert!(!is_used);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn user_email_exists_with_used_email_returns_true() {
        let user = insert_test_user(None).await;

        let is_used = user_email_exists(&user.email).await;

        assert!(is_used);
    }

    #[tokio::test]
    async fn user_username_exists_with_unused_username_returns_false() {
        let username = fake_username();

        let is_used = user_username_exists(&username).await;

        assert!(!is_used);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn user_username_exists_with_used_username_returns_true() {
        let user = insert_test_user(None).await;

        let is_used = user_username_exists(&user.username).await;

        assert!(is_used);
    }
}
