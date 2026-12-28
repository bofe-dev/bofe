use cached::{AsyncRedisCache, concurrent_cached};
use uuid::Uuid;
use validator::{Validate, ValidationError, ValidationErrors};

use crate::constants::{CACHE_PREFIX_GET_LABELS, ERROR_ALREADY_EXISTS, ERROR_IS_INVALID};
use crate::models::{Label, User};
use crate::params::LabelParams;

use super::{AsyncRedisCacheExt, OrValidationErrors, ValidationErrorsExt, ValidatorResult, redis_cache_store};

async fn delete_label_cache(label: &Label<'_>) {
    GET_LABELS.cache_delete(CACHE_PREFIX_GET_LABELS, &label.user_id).await;
}

pub async fn delete_label(label: &Label<'_>) -> sqlx::Result<bool> {
    let db_pool = crate::db_pool().await;

    sqlx::query_scalar!(
        r#"DELETE FROM labels
        WHERE id = $1 AND NOT EXISTS (
            SELECT 1 FROM file_nodes WHERE user_id = $2 AND $1 = ANY(label_ids)
        )
        RETURNING id"#,
        label.id,      // $1
        label.user_id  // $2
    )
    .fetch_one(db_pool)
    .await?;

    delete_label_cache(label).await;

    Ok(true)
}

pub async fn get_label_by_id<'a>(id: Uuid) -> sqlx::Result<Label<'a>> {
    let db_pool = crate::db_pool().await;

    sqlx::query_as!(
        Label,
        "SELECT id, user_id, name, color_code, created_at, updated_at FROM labels WHERE id = $1 LIMIT 1",
        id, // $1
    )
    .fetch_one(db_pool)
    .await
}

#[concurrent_cached(
    map_error = r##"|_| sqlx::Error::RowNotFound"##,
    convert = r#"{ user.id }"#,
    ty = "AsyncRedisCache<Uuid, Vec<Label<'_>>>",
    create = r##"{ redis_cache_store(CACHE_PREFIX_GET_LABELS).await }"##
)]
pub async fn get_labels<'a>(user: &User<'_>) -> sqlx::Result<Vec<Label<'a>>> {
    let db_pool = crate::db_pool().await;

    sqlx::query_as!(
        Label,
        "SELECT id, user_id, name, color_code, created_at, updated_at FROM labels WHERE user_id = $1 ORDER BY name ASC",
        user.id, // $1
    )
    .fetch_all(db_pool)
    .await
}

pub(crate) async fn validate_label_ids(user: &User<'_>, label_ids: &[Uuid]) -> Result<(), ValidationError> {
    if label_ids.is_empty() {
        return Ok(());
    }

    let Ok(labels) = get_labels(user).await else {
        return Err(ERROR_IS_INVALID.clone());
    };

    if label_ids.iter().any(|id| !labels.iter().any(|label| label.id == *id)) {
        return Err(ERROR_IS_INVALID.clone());
    }

    Ok(())
}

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

    delete_label_cache(&label).await;

    Ok(label)
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use crate::commands::update_file_node;
    use crate::params::{LabelParams, UpdateFileNodeParams};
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
                color_code: ColorCode::from_str(color_code).unwrap(),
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
            color_code: ColorCode::from_str("#999").unwrap(),
        };

        assert!(insert_label(&user, params(name.clone())).await.is_ok());
        assert!(insert_label(&user, params(name.to_uppercase())).await.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn delete_label_with_valid_label_returns_true_and_invalidates_cache() {
        let user = insert_test_user(None).await;
        let label = insert_label(&user, label_params("remove me")).await.unwrap();
        assert_eq!(get_labels(&user).await.unwrap().len(), 1);

        let result = delete_label(&label).await;

        assert!(result.is_ok());
        assert!(result.unwrap());
        assert!(get_labels(&user).await.unwrap().is_empty());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn delete_label_used_by_file_node_returns_err() {
        let user = insert_test_user(None).await;
        let label = insert_label(&user, label_params("in use")).await.unwrap();
        let folder = insert_test_folder(Some(&user), None).await;

        update_file_node(
            &folder,
            UpdateFileNodeParams {
                name: folder.name.to_string(),
                label_ids: vec![label.id],
                visibility: folder.visibility,
            },
        )
        .await
        .unwrap();

        let result = delete_label(&label).await;

        assert!(result.is_err());
        assert_eq!(get_labels(&user).await.unwrap().len(), 1);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_label_by_id_with_other_users_label_returns_err() {
        let owner = insert_test_user(None).await;
        let other_user = insert_test_user(None).await;
        let label = insert_label(&owner, label_params("private label")).await.unwrap();

        let result = get_label_by_id(label.id)
            .await
            .and_then(|label| label.with_user(&other_user));

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_labels_without_labels_returns_empty() {
        let user = insert_test_user(None).await;

        let result = get_labels(&user).await;

        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_labels_returns_current_users_labels_in_name_order() {
        let user = insert_test_user(None).await;
        let other_user = insert_test_user(None).await;

        let zebra = insert_label(&user, label_params("zebra")).await.unwrap();
        let alpha = insert_label(&user, label_params("alpha")).await.unwrap();
        insert_label(&other_user, label_params("other")).await.unwrap();

        let result = get_labels(&user).await.unwrap();

        assert_eq!(result.len(), 2);
        assert_eq!(result[0].id, alpha.id);
        assert_eq!(result[1].id, zebra.id);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_label_invalidates_get_labels_cache() {
        let user = insert_test_user(None).await;

        assert!(get_labels(&user).await.unwrap().is_empty());

        insert_label(&user, label_params("new label")).await.unwrap();

        let result = get_labels(&user).await.unwrap();

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].name, "new label");
    }

    fn label_params(name: &str) -> LabelParams {
        LabelParams {
            name: name.to_owned(),
            color_code: ColorCode::from_str("#999").unwrap(),
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_label_with_blank_name_returns_err() {
        let user = insert_test_user(None).await;

        let result = insert_label(
            &user,
            LabelParams {
                name: String::new(),
                color_code: ColorCode::from_str("#999").unwrap(),
            },
        )
        .await;

        assert!(result.is_err());
    }
}
