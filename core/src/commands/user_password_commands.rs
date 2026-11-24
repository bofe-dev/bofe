use validator::{Validate, ValidationErrors};

use crate::constants::{ERROR_IS_INVALID, ERROR_PASSWORD_MUST_CHANGE};
use crate::enums::{ConfirmationAction, CountryCode, LanguageCode};
use crate::models::{Confirmation, User};
use crate::params::{ConfirmationParams, ResetPasswordParams, UpdatePasswordParams};

use super::*;

pub async fn confirm_user_password_reset(confirmation_params: ConfirmationParams) -> ValidatorResult {
    finish_confirmation(
        confirmation_params,
        ConfirmationAction::ResetPassword,
        async move |confirmation| {
            let db_pool = crate::db_pool().await;
            let user = confirmation.user().await.or_validation_errors()?;
            let new_password = random_string(12..=16);

            sqlx::query!(
                "UPDATE users SET encrypted_password = $2 WHERE disabled_at IS NULL AND id = $1",
                user.id,                         // $1
                encrypt_password(&new_password), // $2
            )
            .execute(db_pool)
            .await
            .or_validation_errors()?;

            crate::jobs_storage()
                .await
                .push_new_password(&user, &new_password)
                .await;

            delete_user_cache(&user).await;

            Ok(())
        },
    )
    .await
}

pub async fn send_user_password_reset_confirmation<'a>(params: ResetPasswordParams) -> sqlx::Result<Confirmation<'a>> {
    let user = get_user_by_username_or_email(&params.username_or_email).await?;

    insert_confirmation(&user, ConfirmationAction::ResetPassword).await
}

pub async fn update_user_password<'a>(user: &User<'_>, params: UpdatePasswordParams) -> ValidatorResult<User<'a>> {
    params.validate()?;

    let mut validation_errors = ValidationErrors::new();

    if !user.verify_password(&params.current_password) {
        validation_errors.add("current_password", ERROR_IS_INVALID.clone());

        return Err(validation_errors);
    }

    if params.current_password == params.new_password {
        validation_errors.add("new_password", ERROR_PASSWORD_MUST_CHANGE.clone());

        return Err(validation_errors);
    }

    let db_pool = crate::db_pool().await;
    let encrypted_password = encrypt_password(&params.new_password);

    let updated_user = sqlx::query_as!(
        User,
        r#"UPDATE users SET encrypted_password = $2 WHERE disabled_at IS NULL AND id = $1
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
        user.id,            // $1
        encrypted_password, // $2
    )
    .fetch_one(db_pool)
    .await
    .or_validation_errors()?;

    crate::jobs_storage().await.push_password_changed(user).await;

    delete_user_cache(user).await;

    Ok(updated_user)
}

#[cfg(test)]
mod tests {
    use crate::test_utils::{fake_name, fake_password, insert_test_confirmation, insert_test_user};

    use super::*;

    #[tokio::test(flavor = "multi_thread")]
    async fn confirm_user_password_reset_with_invalid_code_returns_err() {
        let confirmation = insert_test_confirmation(Some(ConfirmationAction::ResetPassword)).await;

        let result = confirm_user_password_reset(ConfirmationParams {
            id: confirmation.id,
            code: fake_name(),
        })
        .await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn send_user_password_reset_confirmation_with_valid_username_returns_ok() {
        let user = insert_test_user(None).await;

        let result = send_user_password_reset_confirmation(ResetPasswordParams {
            username_or_email: user.username.to_string(),
        })
        .await;

        assert!(result.is_ok());

        let returned_confirmation = result.unwrap();

        assert_eq!(returned_confirmation.user_id, user.id);
        assert_eq!(returned_confirmation.action, ConfirmationAction::ResetPassword);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn send_user_password_reset_confirmation_with_valid_email_returns_ok() {
        let user = insert_test_user(None).await;

        let _ = set_user_email_verified(&user).await;

        let result = send_user_password_reset_confirmation(ResetPasswordParams {
            username_or_email: user.email.to_string(),
        })
        .await;

        assert!(result.is_ok());

        let returned_confirmation = result.unwrap();

        assert_eq!(returned_confirmation.user_id, user.id);
        assert_eq!(returned_confirmation.action, ConfirmationAction::ResetPassword);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn send_user_password_reset_confirmation_with_unconfirmed_email_returns_err() {
        let user = insert_test_user(None).await;

        let result = send_user_password_reset_confirmation(ResetPasswordParams {
            username_or_email: user.email.to_string(),
        })
        .await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn update_user_password_with_valid_params_returns_ok() {
        let password = fake_password();
        let user = insert_test_user(Some(&password)).await;
        let new_password = fake_password();

        let result = update_user_password(
            &user,
            UpdatePasswordParams {
                current_password: password,
                new_password: new_password.clone(),
            },
        )
        .await;

        assert!(result.is_ok());

        let updated_user = result.unwrap();

        assert_eq!(updated_user.id, user.id);
        assert!(updated_user.verify_password(&new_password));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn update_user_password_with_invalid_current_password_returns_err() {
        let wrong_password = fake_password();
        let user = insert_test_user(None).await;
        let new_password = fake_password();

        let result = update_user_password(
            &user,
            UpdatePasswordParams {
                current_password: wrong_password,
                new_password: new_password.clone(),
            },
        )
        .await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn update_user_password_with_empty_password_returns_err() {
        let password = fake_password();
        let user = insert_test_user(Some(&password)).await;

        let result = update_user_password(
            &user,
            UpdatePasswordParams {
                current_password: password,
                new_password: String::new(),
            },
        )
        .await;

        assert!(result.is_err());
    }
}
