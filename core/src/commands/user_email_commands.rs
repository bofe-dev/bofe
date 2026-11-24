use validator::{Validate, ValidationErrors};

use crate::db_pool;
use crate::enums::{ConfirmationAction, CountryCode, LanguageCode};
use crate::models::{Confirmation, User};
use crate::params::{ConfirmationParams, UpdateEmailParams};

use super::{OrValidationErrors, ValidatorResult, delete_user_cache, finish_confirmation, insert_confirmation};

pub async fn confirm_user_email<'a>(
    user: &User<'_>,
    confirmation_params: ConfirmationParams,
) -> ValidatorResult<User<'a>> {
    finish_confirmation(
        confirmation_params,
        ConfirmationAction::VerifyEmail,
        async move |confirmation| {
            if confirmation.user_id != user.id {
                return Err(ValidationErrors::new());
            }

            set_user_email_verified(user).await.or_validation_errors()
        },
    )
    .await
}

pub async fn send_user_email_confirmation<'a>(user: &User<'_>) -> sqlx::Result<Confirmation<'a>> {
    if user.email_is_verified() {
        return Err(sqlx::Error::RowNotFound);
    }

    insert_confirmation(user, ConfirmationAction::VerifyEmail).await
}

pub async fn set_user_email_verified<'a>(user: &User<'_>) -> sqlx::Result<User<'a>> {
    let db_pool = crate::db_pool().await;

    let updated_user = sqlx::query_as!(
        User,
        r#"UPDATE users SET email_verified_at = current_timestamp
        WHERE disabled_at IS NULL AND email_verified_at IS NULL AND id = $1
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
        user.id, // $1
    )
    .fetch_one(db_pool)
    .await?;

    delete_user_cache(user).await;

    Ok(updated_user)
}

pub async fn update_user_email<'a>(user: &User<'_>, params: UpdateEmailParams) -> ValidatorResult<User<'a>> {
    params.validate()?;

    let db_pool = db_pool().await;

    let updated_user = sqlx::query_as!(
        User,
        r#"UPDATE users SET email = $2, email_verified_at = NULL WHERE disabled_at IS NULL AND id = $1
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
        user.id,      // $1
        params.email, // $2
    )
    .fetch_one(db_pool)
    .await
    .or_validation_errors()?;

    delete_user_cache(user).await;

    Ok(updated_user)
}

#[cfg(test)]
mod tests {
    use crate::test_utils::{fake_email, fake_name, insert_test_confirmation, insert_test_user};

    use super::*;

    #[tokio::test(flavor = "multi_thread")]
    async fn confirm_user_email_with_invalid_code_returns_err() {
        let confirmation = insert_test_confirmation(Some(ConfirmationAction::VerifyEmail)).await;
        let user = confirmation.user().await.unwrap();

        let result = confirm_user_email(
            &user,
            ConfirmationParams {
                id: confirmation.id,
                code: fake_name(),
            },
        )
        .await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn send_user_email_confirmation_with_valid_params_returns_ok() {
        let user = insert_test_user(None).await;

        let result = send_user_email_confirmation(&user).await;

        assert!(result.is_ok());

        let returned_confirmation = result.unwrap();

        assert_eq!(returned_confirmation.user_id, user.id);
        assert_eq!(returned_confirmation.action, ConfirmationAction::VerifyEmail);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn set_user_email_confirmed_with_valid_params_returns_ok() {
        let user = insert_test_user(None).await;

        let result = set_user_email_verified(&user).await;

        assert!(result.is_ok());

        let updated_user = result.unwrap();

        assert_eq!(updated_user.id, user.id);
        assert_eq!(updated_user.email, user.email);
        assert!(updated_user.email_is_verified());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn set_user_email_confirmed_with_confirmed_email_returns_err() {
        let user = insert_test_user(None).await;

        let result = set_user_email_verified(&user).await;

        assert!(result.is_ok());

        let result = set_user_email_verified(&user).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn update_user_email_with_valid_params_returns_ok() {
        let user = insert_test_user(None).await;
        let email = fake_email();

        let result = update_user_email(&user, UpdateEmailParams { email: email.clone() }).await;

        assert!(result.is_ok());

        let updated_user = result.unwrap();

        assert_eq!(updated_user.id, user.id);
        assert_eq!(updated_user.email, email);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn update_user_email_with_empty_email_returns_err() {
        let user = insert_test_user(None).await;

        let result = update_user_email(&user, UpdateEmailParams { email: String::new() }).await;

        assert!(result.is_err());
    }
}
