use validator::{Validate, ValidationErrors};

use crate::constants::ERROR_ALREADY_EXISTS;
use crate::models::{Label, User};
use crate::params::LabelParams;

use super::{OrValidationErrors, ValidationErrorsExt, ValidatorResult};

pub async fn insert_label<'a>(user: &User<'_>, mut params: LabelParams) -> ValidatorResult<Label<'a>> {
    params.name = params.name.trim().to_owned();
    params.validate()?;

    let db_pool = crate::db_pool().await;
    let name = params.name.as_str();
    let name_exists = sqlx::query_scalar!(
        r#"SELECT EXISTS(SELECT 1 FROM labels WHERE user_id = $1 AND name = $2::citext) AS "exists!""#,
        user.id, // $1
        name,    // $2
    )
    .fetch_one(db_pool)
    .await
    .or_validation_errors()?;

    if name_exists {
        return Err(ValidationErrors::with("name", ERROR_ALREADY_EXISTS.clone()));
    }

    let label = sqlx::query_as!(
        Label,
        "INSERT INTO labels (user_id, name, color_code) VALUES ($1, $2, $3)
        RETURNING id, user_id, name, color_code, created_at, updated_at",
        user.id,                // $1
        name,                   // $2
        params.color_code as _, // $3
    )
    .fetch_one(db_pool)
    .await
    .or_validation_errors()?;

    Ok(label)
}

#[cfg(test)]
mod tests {
    use crate::params::LabelParams;
    use crate::test_utils::*;
    use crate::types::ColorCode;

    use super::*;

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_label_with_valid_params_returns_ok() {
        let user = insert_test_user(None).await;
        let name = fake_name();
        let color_code = "#123456";

        let result = insert_label(
            &user,
            LabelParams {
                name: name.clone(),
                color_code: ColorCode::try_from(color_code).unwrap(),
            },
        )
        .await;

        assert!(result.is_ok());

        let label = result.unwrap();

        assert_eq!(label.user_id, user.id);
        assert_eq!(label.name, name);
        assert_eq!(label.color_code.0, color_code);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_label_with_duplicate_name_for_user_returns_err() {
        let user = insert_test_user(None).await;
        let name = fake_name();

        let params = |name| LabelParams {
            name,
            color_code: ColorCode::try_from("#999").unwrap(),
        };

        assert!(insert_label(&user, params(name.clone())).await.is_ok());
        assert!(insert_label(&user, params(name.to_uppercase())).await.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_label_with_blank_name_returns_err() {
        let user = insert_test_user(None).await;

        let result = insert_label(
            &user,
            LabelParams {
                name: String::new(),
                color_code: ColorCode::try_from("#999").unwrap(),
            },
        )
        .await;

        assert!(result.is_err());
    }
}
