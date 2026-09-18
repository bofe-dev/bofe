use validator::{Validate, ValidationErrors};

use crate::constants::{ERROR_ALREADY_EXISTS, ERROR_IS_INVALID};
use crate::enums::FileNodeVisibility;
use crate::models::FileNode;
use crate::params::{UpdateFileNodeNameParams, UpdateFileNodeParams, UpdateFileNodeVisibilityParams};

use super::{OrValidationErrors, ValidationErrorsExt, ValidatorResult, delete_file_node_cache, file_node_name_exists};

pub async fn update_file_node<'a>(
    file_node: &FileNode<'_>,
    params: UpdateFileNodeParams,
) -> ValidatorResult<FileNode<'a>> {
    params.validate()?;

    let user = file_node.user().await.or_validation_errors()?;
    let parent = file_node.parent().await.or_validation_errors()?;
    let name = params.name.trim();

    if file_node_name_exists(&user, parent.as_ref(), name).await {
        return Err(ValidationErrors::with("name", ERROR_ALREADY_EXISTS.clone()));
    }

    if let Some(parent) = parent
        && !parent.visibility.is_allowed_for_child(params.visibility)
    {
        return Err(ValidationErrors::with("visibility", ERROR_IS_INVALID.clone()));
    }

    let db_pool = crate::db_pool().await;

    let updated_file_node = sqlx::query_as!(
        FileNode,
        r#"UPDATE file_nodes SET name = $2, visibility = $3 WHERE id = $1
        RETURNING
            id,
            user_id,
            parent_id,
            blob_id,
            name,
            visibility AS "visibility!: FileNodeVisibility",
            trashed_at,
            created_at,
            updated_at"#,
        file_node.id,           // $1
        name,                   // $2
        params.visibility as _, // $3
    )
    .fetch_one(db_pool)
    .await
    .or_validation_errors()?;

    delete_file_node_cache(file_node).await;

    Ok(updated_file_node)
}

pub async fn update_file_node_name<'a>(
    file_node: &FileNode<'_>,
    params: UpdateFileNodeNameParams,
) -> ValidatorResult<FileNode<'a>> {
    params.validate()?;

    let user = file_node.user().await.or_validation_errors()?;
    let parent = file_node.parent().await.or_validation_errors()?;
    let name = params.name.trim();

    if file_node_name_exists(&user, parent.as_ref(), name).await {
        return Err(ValidationErrors::with("name", ERROR_ALREADY_EXISTS.clone()));
    }

    let db_pool = crate::db_pool().await;

    let updated_file_node = sqlx::query_as!(
        FileNode,
        r#"UPDATE file_nodes SET name = $2 WHERE id = $1
        RETURNING
            id,
            user_id,
            parent_id,
            blob_id,
            name,
            visibility AS "visibility!: FileNodeVisibility",
            trashed_at,
            created_at,
            updated_at"#,
        file_node.id, // $1
        name,         // $2
    )
    .fetch_one(db_pool)
    .await
    .or_validation_errors()?;

    delete_file_node_cache(file_node).await;

    Ok(updated_file_node)
}

pub async fn update_file_node_visibility<'a>(
    file_node: &FileNode<'_>,
    params: UpdateFileNodeVisibilityParams,
) -> ValidatorResult<FileNode<'a>> {
    let parent = file_node.parent().await.or_validation_errors()?;

    if let Some(parent) = parent
        && !parent.visibility.is_allowed_for_child(params.visibility)
    {
        return Err(ValidationErrors::with("visibility", ERROR_IS_INVALID.clone()));
    }

    let db_pool = crate::db_pool().await;

    let updated_file_node = sqlx::query_as!(
        FileNode,
        r#"UPDATE file_nodes SET visibility = $2 WHERE id = $1
        RETURNING
            id,
            user_id,
            parent_id,
            blob_id,
            name,
            visibility AS "visibility!: FileNodeVisibility",
            trashed_at,
            created_at,
            updated_at"#,
        file_node.id,           // $1
        params.visibility as _, // $2
    )
    .fetch_one(db_pool)
    .await
    .or_validation_errors()?;

    delete_file_node_cache(file_node).await;

    Ok(updated_file_node)
}

#[cfg(test)]
mod tests {
    use crate::test_utils::{fake_file_node_visibility, fake_name, insert_test_folder};

    use super::*;

    #[tokio::test(flavor = "multi_thread")]
    async fn update_file_node_with_valid_params_returns_ok() {
        let file_node = insert_test_folder(None).await;
        let name = fake_name();
        let visibility = fake_file_node_visibility();

        let result = update_file_node(
            &file_node,
            UpdateFileNodeParams {
                name: name.clone(),
                visibility,
            },
        )
        .await;

        assert!(result.is_ok());

        let updated_file_node = result.unwrap();

        assert_eq!(updated_file_node.id, file_node.id);
        assert_eq!(updated_file_node.name, name);
        assert_eq!(updated_file_node.visibility, visibility);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn update_file_node_with_empty_name_returns_err() {
        let file_node = insert_test_folder(None).await;
        let visibility = fake_file_node_visibility();

        let result = update_file_node(
            &file_node,
            UpdateFileNodeParams {
                name: String::new(),
                visibility,
            },
        )
        .await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn update_file_node_name_with_valid_params_returns_ok() {
        let file_node = insert_test_folder(None).await;
        let name = fake_name();

        let result = update_file_node_name(&file_node, UpdateFileNodeNameParams { name: name.clone() }).await;

        assert!(result.is_ok());

        let updated_file_node = result.unwrap();

        assert_eq!(updated_file_node.id, file_node.id);
        assert_eq!(updated_file_node.name, name);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn update_file_node_name_with_empty_name_returns_err() {
        let file_node = insert_test_folder(None).await;

        let result = update_file_node_name(&file_node, UpdateFileNodeNameParams { name: String::new() }).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn update_file_node_visibility_with_valid_params_returns_ok() {
        let file_node = insert_test_folder(None).await;
        let visibility = fake_file_node_visibility();

        let result = update_file_node_visibility(&file_node, UpdateFileNodeVisibilityParams { visibility }).await;

        assert!(result.is_ok());

        let updated_file_node = result.unwrap();

        assert_eq!(updated_file_node.id, file_node.id);
        assert_eq!(updated_file_node.visibility, visibility);
    }
}
