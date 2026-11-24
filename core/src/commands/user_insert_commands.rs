use validator::Validate;

use crate::commands::ValidatorResult;
use crate::config::BILLING_CONFIG;
use crate::enums::{CountryCode, LanguageCode};
use crate::models::User;
use crate::params::UserParams;

use super::{OrValidationErrors, encrypt_password};

pub(crate) async fn insert_user<'a>(params: UserParams) -> ValidatorResult<User<'a>> {
    params.validate()?;

    let db_pool = crate::db_pool().await;
    let display_name = params.full_name.split(' ').next().unwrap();
    let encrypted_password = encrypt_password(&params.password);
    let free_quota_bytes = BILLING_CONFIG.free_quota.0 as i64;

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
            country_code,
            free_quota_bytes
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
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
        params.username,             // $1
        params.email.to_lowercase(), // $2
        encrypted_password,          // $3
        display_name,                // $4
        params.full_name,            // $5
        params.birthdate,            // $6
        params.language_code as _,   // $7
        params.country_code as _,    // $8
        free_quota_bytes,            // $9
    )
    .fetch_one(db_pool)
    .await
    .or_validation_errors()?;

    crate::jobs_storage().await.push_new_user(&user).await;

    Ok(user)
}

#[cfg(test)]
mod tests {
    use crate::test_utils::*;

    use super::*;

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
}
