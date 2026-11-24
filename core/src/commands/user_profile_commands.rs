use validator::{Validate, ValidationErrors};

use crate::commands::ValidatorResult;
use crate::constants::ERROR_IS_INVALID;
use crate::models::{Blob, User};
use crate::params::UpdateProfileParams;

use super::{OrValidationErrors, ValidationErrorsExt, delete_user_cache};

pub async fn update_user_profile<'a>(user: &User<'_>, params: UpdateProfileParams) -> ValidatorResult<User<'a>> {
    params.validate()?;

    let db_pool = crate::db_pool().await;

    let full_name = params.full_name.trim();
    let display_name = params.display_name.trim();

    let updated_user = sqlx::query_as!(
        User,
        r#"UPDATE users
        SET full_name = $2, display_name = $3, birthdate = $4, language_code = $5, country_code = $6
        WHERE disabled_at IS NULL AND id = $1
        RETURNING
            id,
            username,
            email,
            email_verified_at,
            encrypted_password,
            full_name,
            display_name,
            birthdate,
            language_code AS "language_code!: crate::enums::LanguageCode",
            country_code AS "country_code!: crate::enums::CountryCode",
            avatar_image_blob_id,
            total_space_bytes,
            free_quota_bytes,
            polar_subscription_id,
            polar_subscription_canceled_at,
            polar_subscription_started_at,
            polar_subscription_ends_at,
            created_at,
            updated_at"#,
        user.id,                   // $1
        full_name,                 // $2
        display_name,              // $3
        params.birthdate,          // $4
        params.language_code as _, // $5
        params.country_code as _,  // $6
    )
    .fetch_one(db_pool)
    .await
    .or_validation_errors()?;

    delete_user_cache(user).await;

    Ok(updated_user)
}

pub async fn update_user_avatar_image<'a>(user: &User<'_>, blob: Option<&Blob<'_>>) -> ValidatorResult<User<'a>> {
    if let Some(blob) = blob
        && !blob.file_type.is_raster_image()
    {
        return Err(ValidationErrors::with("file", (*ERROR_IS_INVALID).clone()));
    }

    let db_pool = crate::db_pool().await;

    let blob_id = blob.map(|b| b.id);

    let updated_user = sqlx::query_as!(
        User,
        r#"UPDATE users
        SET avatar_image_blob_id = $2
        WHERE disabled_at IS NULL AND id = $1
        RETURNING
            id,
            username,
            email,
            email_verified_at,
            encrypted_password,
            full_name,
            display_name,
            birthdate,
            language_code AS "language_code!: crate::enums::LanguageCode",
            country_code AS "country_code!: crate::enums::CountryCode",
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
        blob_id  // $2
    )
    .fetch_one(db_pool)
    .await
    .or_validation_errors()?;

    delete_user_cache(user).await;

    Ok(updated_user)
}

#[cfg(test)]
mod tests {
    use crate::enums::LanguageCode;
    use crate::test_utils::*;

    use super::*;

    #[tokio::test(flavor = "multi_thread")]
    async fn update_user_profile_with_valid_params_returns_updated_user() {
        let user = insert_test_user(None).await;
        let full_name = fake_name();
        let display_name = fake_name();
        let birthdate = fake_birthdate();
        let language_code = LanguageCode::Es;
        let country_code = fake_country_code();

        let result = update_user_profile(
            &user,
            UpdateProfileParams {
                full_name: full_name.clone(),
                display_name: display_name.clone(),
                birthdate,
                language_code,
                country_code,
            },
        )
        .await;

        assert!(result.is_ok());

        let updated_user = result.unwrap();

        assert_eq!(updated_user.full_name, full_name);
        assert_eq!(updated_user.display_name, display_name);
        assert_eq!(updated_user.birthdate, birthdate);
        assert_eq!(updated_user.language_code, language_code);
        assert_eq!(updated_user.country_code, country_code);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn update_user_profile_with_empty_fields_returns_err() {
        let user = insert_test_user(None).await;

        let result = update_user_profile(
            &user,
            UpdateProfileParams {
                full_name: String::new(),
                display_name: String::new(),
                birthdate: fake_birthdate(),
                language_code: LanguageCode::Es,
                country_code: fake_country_code(),
            },
        )
        .await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn update_user_avatar_image_with_non_image_blob_returns_err() {
        let user = insert_test_user(None).await;
        let blob = insert_test_blob().await;

        let result = update_user_avatar_image(&user, Some(&blob)).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn update_user_avatar_image_with_valid_image_returns_updated_user() {
        let user = insert_test_user(None).await;
        let blob = insert_test_image_blob().await;

        let result = update_user_avatar_image(&user, Some(&blob)).await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap().avatar_image_blob_id, Some(blob.id));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn update_user_avatar_image_with_null_blob_removes_avatar_image() {
        let user = insert_test_user(None).await;
        let blob = insert_test_image_blob().await;
        let user_with_avatar = update_user_avatar_image(&user, Some(&blob)).await.unwrap();

        let result = update_user_avatar_image(&user_with_avatar, None).await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap().avatar_image_blob_id, None);
    }
}
