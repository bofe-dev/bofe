use uuid::Uuid;

use validator::{Validate, ValidationErrors};

use crate::commands::ValidationErrorsExt;
use crate::config::CONFIRMATION_CONFIG;
use crate::constants::ERROR_IS_INVALID;
use crate::enums::ConfirmationAction;
use crate::models::{Confirmation, User};
use crate::params::ConfirmationParams;

use super::{ValidatorResult, encrypt_password, random_numeric_string};

async fn delete_confirmation(confirmation: &Confirmation<'_>) -> sqlx::Result<()> {
    let db_pool = crate::db_pool().await;

    sqlx::query!("DELETE FROM confirmations WHERE id = $1", confirmation.id)
        .execute(db_pool)
        .await?;

    Ok(())
}

pub(crate) async fn finish_confirmation<'a, F, IF, T>(
    params: ConfirmationParams,
    action: ConfirmationAction,
    on_success: F,
) -> ValidatorResult<T>
where
    F: Fn(Confirmation<'a>) -> IF,
    IF: std::future::IntoFuture<Output = ValidatorResult<T>>,
{
    params.validate()?;

    let confirmation = get_confirmation_by_id(params.id)
        .await
        .map_err(|_| ValidationErrors::new())?;

    let db_pool = crate::db_pool().await;

    if confirmation.action != action {
        return Err(ValidationErrors::new());
    }

    if !confirmation.verify_code(&params.code) {
        if confirmation.pending_attempts > 1 {
            let _ = sqlx::query!(
                "UPDATE confirmations SET pending_attempts = pending_attempts - 1 WHERE id = $1",
                confirmation.id
            )
            .execute(db_pool)
            .await;
        } else {
            let _ = delete_confirmation(&confirmation).await;
        }

        return Err(ValidationErrors::with("confirmation_code", ERROR_IS_INVALID.clone()));
    }

    let result = on_success(confirmation.clone()).await;

    match result {
        Ok(success) => {
            let _ = delete_confirmation(&confirmation).await;

            Ok(success)
        }
        Err(errors) => Err(errors),
    }
}

pub async fn get_confirmation_by_id<'a>(id: Uuid) -> sqlx::Result<Confirmation<'a>> {
    let db_pool = crate::db_pool().await;

    sqlx::query_as!(
        Confirmation,
        r#"SELECT
            id,
            user_id,
            action as "action!: ConfirmationAction",
            encrypted_code,
            pending_attempts,
            created_at,
            updated_at
        FROM confirmations
        WHERE id = $1 AND pending_attempts > 0 AND expires_at > current_timestamp
        LIMIT 1"#,
        id
    )
    .fetch_one(db_pool)
    .await
}

pub(crate) async fn insert_confirmation<'a>(
    user: &User<'_>,
    action: ConfirmationAction,
) -> sqlx::Result<Confirmation<'a>> {
    let db_pool = crate::db_pool().await;

    let _ = sqlx::query!(
        "DELETE FROM confirmations WHERE user_id = $1 AND action = $2",
        user.id,                      // $1
        action as ConfirmationAction, // $2
    )
    .execute(db_pool)
    .await;

    let code = random_numeric_string(CONFIRMATION_CONFIG.code_length);

    if cfg!(debug_assertions) {
        println!("CONFIRMATION CODE: {}", code);
    }

    let encrypted_code = encrypt_password(&code);

    let result = sqlx::query_as!(
        Confirmation,
        r#"INSERT INTO confirmations (user_id, action, encrypted_code) VALUES ($1, $2, $3)
            RETURNING
                id,
                user_id,
                action as "action!: ConfirmationAction",
                encrypted_code,
                pending_attempts,
                created_at,
                updated_at"#,
        user.id,                      // $1
        action as ConfirmationAction, // $2
        encrypted_code                // $3
    )
    .fetch_one(db_pool)
    .await;

    match result {
        Ok(confirmation) => {
            crate::jobs_storage()
                .await
                .push_new_confirmation(&confirmation, &code)
                .await;

            Ok(confirmation)
        }
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use crate::test_utils::*;

    use super::*;

    #[tokio::test(flavor = "multi_thread")]
    async fn delete_confirmation_with_valid_params_returns_ok() {
        let confirmation = insert_test_confirmation(None).await;

        let result = delete_confirmation(&confirmation).await;

        assert!(result.is_ok());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn finish_confirmation_with_invalid_code_returns_err() {
        let confirmation = insert_test_confirmation(None).await;
        let code = fake_name();

        let result = finish_confirmation(
            ConfirmationParams {
                id: confirmation.id,
                code,
            },
            confirmation.action,
            |_| async { Ok(()) },
        )
        .await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_confirmation_by_id_with_valid_params_returns_ok() {
        let confirmation = insert_test_confirmation(None).await;

        let result = get_confirmation_by_id(confirmation.id).await;

        assert!(result.is_ok());

        let returned_confirmation = result.unwrap();

        assert_eq!(returned_confirmation.id, confirmation.id);
        assert_eq!(returned_confirmation.user_id, confirmation.user_id);
        assert_eq!(returned_confirmation.action, confirmation.action);
    }

    #[tokio::test]
    async fn get_confirmation_by_id_with_invalid_id_returns_err() {
        let result = get_confirmation_by_id(fake_uuid()).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_confirmation_with_valid_params_returns_ok() {
        let user = insert_test_user(None).await;
        let action = fake_confirmation_action();

        let result = insert_confirmation(&user, action).await;

        assert!(result.is_ok());

        let confirmation = result.unwrap();

        assert_eq!(confirmation.user_id, user.id);
        assert_eq!(confirmation.action, action);
    }
}
