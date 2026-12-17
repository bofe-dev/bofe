use uuid::Uuid;
use validator::{Validate, ValidateRegex, ValidationErrors};

use crate::constants::{ERROR_IS_INVALID, REGEX_FILE_NAME};
use crate::enums::FileNodeVisibility;
use crate::models::{Blob, FileNode, User};
use crate::params::FolderParams;

use super::{
    OrValidationErrors, ValidationErrorsExt, ValidatorResult, delete_file_node_cache, delete_user_space_cache,
    get_folder_by_user_and_id, suggest_file_node_name,
};

async fn insert_file_node<'a>(
    user: &User<'_>,
    parent: Option<&FileNode<'_>>,
    blob: Option<&Blob<'_>>,
    name: &str,
    visibility: FileNodeVisibility,
) -> ValidatorResult<FileNode<'a>> {
    if let Some(parent) = parent
        && !parent.visibility.is_allowed_for_child(visibility)
    {
        return Err(ValidationErrors::with("visibility", ERROR_IS_INVALID.clone()));
    }

    let db_pool = crate::db_pool().await;

    let parent_id = parent.map(|p| p.id);
    let blob_id = blob.map(|b| b.id);
    let name = suggest_file_node_name(user, parent, name).await;

    let file_node = sqlx::query_as!(
        FileNode,
        r#"INSERT INTO file_nodes (user_id, parent_id, blob_id, name, visibility) VALUES ($1, $2, $3, $4, $5)
        RETURNING
            id,
            user_id,
            parent_id,
            blob_id,
            name,
            visibility AS "visibility!: FileNodeVisibility",
            is_file,
            is_folder,
            trashed_at,
            created_at,
            updated_at"#,
        user.id,         // $1
        parent_id,       // $2
        blob_id,         // $3
        name,            // $4
        visibility as _, // $5
    )
    .fetch_one(db_pool)
    .await
    .or_validation_errors()?;

    delete_file_node_cache(&file_node).await;
    delete_user_space_cache(user).await;

    if file_node.is_file {
        crate::jobs_storage().await.push_usage_billing_changed(user).await;
    }

    Ok(file_node)
}

pub async fn insert_file<'a>(
    user: &User<'_>,
    parent_id: Option<Uuid>,
    blob: &Blob<'_>,
    name: &str,
) -> ValidatorResult<FileNode<'a>> {
    let parent = if let Some(parent_id) = parent_id {
        Some(
            &get_folder_by_user_and_id(user, parent_id, Some(user))
                .await
                .or_validation_errors_with("parent_id", ERROR_IS_INVALID.clone())?,
        )
    } else {
        None
    };

    if !name.validate_regex(REGEX_FILE_NAME.clone()) {
        return Err(ValidationErrors::with("name", ERROR_IS_INVALID.clone()));
    }

    let visibility = parent.as_ref().map(|p| p.visibility).unwrap_or_default();

    insert_file_node(user, parent, Some(blob), name, visibility).await
}

pub async fn insert_folder<'a>(user: &User<'_>, params: FolderParams) -> ValidatorResult<FileNode<'a>> {
    params.validate()?;

    let parent = if let Some(parent_id) = params.parent_id {
        Some(
            &get_folder_by_user_and_id(user, parent_id, Some(user))
                .await
                .or_validation_errors_with("parent_id", ERROR_IS_INVALID.clone())?,
        )
    } else {
        None
    };

    insert_file_node(user, parent, None, &params.name, params.visibility).await
}

#[cfg(test)]
mod tests {
    use crate::commands::get_file_nodes;
    use crate::test_utils::*;

    use super::*;

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_file_with_valid_params_returns_ok() {
        let parent = insert_test_folder(None, None).await;
        let user = parent.user().await.unwrap();
        let blob = insert_test_blob().await;
        let name = fake_name();

        let result = insert_file(&user, Some(parent.id), &blob, &name).await;

        assert!(result.is_ok());

        let file = result.unwrap();

        assert_eq!(file.user_id, user.id);
        assert_eq!(file.parent_id, Some(parent.id));
        assert_eq!(file.name, name);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_file_without_parent_returns_ok() {
        let user = insert_test_user(None).await;
        let blob = insert_test_blob().await;
        let name = fake_name();

        let result = insert_file(&user, None, &blob, &name).await;

        assert!(result.is_ok());

        let file = result.unwrap();

        assert_eq!(file.user_id, user.id);
        assert!(file.parent_id.is_none());
        assert_eq!(file.name, name);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_file_with_invalid_parent_returns_err() {
        let user = insert_test_user(None).await;
        let parent = insert_test_folder(None, None).await;
        let blob = insert_test_blob().await;
        let name = fake_name();

        let result = insert_file(&user, Some(parent.id), &blob, &name).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_folder_with_valid_params_returns_ok() {
        let parent = insert_test_folder(None, None).await;
        let user = parent.user().await.unwrap();
        let name = fake_name();

        let result = insert_folder(
            &user,
            FolderParams {
                parent_id: Some(parent.id),
                name: name.clone(),
                visibility: parent.visibility,
            },
        )
        .await;

        assert!(result.is_ok());

        let folder = result.unwrap();

        assert_eq!(folder.user_id, user.id);
        assert_eq!(folder.parent_id, Some(parent.id));
        assert_eq!(folder.name, name);
        assert_eq!(folder.visibility, parent.visibility);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_folder_without_parent_returns_ok() {
        let user = insert_test_user(None).await;
        let name = fake_name();
        let visibility = fake_file_node_visibility();

        let result = insert_folder(
            &user,
            FolderParams {
                parent_id: None,
                name: name.clone(),
                visibility,
            },
        )
        .await;

        assert!(result.is_ok());

        let folder = result.unwrap();

        assert_eq!(folder.user_id, user.id);
        assert!(folder.parent_id.is_none());
        assert_eq!(folder.name, name);
        assert_eq!(folder.visibility, visibility);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_folder_with_invalid_parent_returns_err() {
        let user = insert_test_user(None).await;
        let parent = insert_test_folder(None, None).await;
        let name = fake_name();

        let result = insert_folder(
            &user,
            FolderParams {
                parent_id: Some(parent.id),
                name,
                visibility: parent.visibility,
            },
        )
        .await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_file_invalidates_parent_file_nodes_cache() {
        let parent = insert_test_folder(None, None).await;
        let user = parent.user().await.unwrap();
        let blob = insert_test_blob().await;

        assert!(get_file_nodes(&user, Some(&parent)).await.unwrap().is_empty());

        let file = insert_file(&user, Some(parent.id), &blob, &fake_name()).await.unwrap();

        let file_nodes = get_file_nodes(&user, Some(&parent)).await.unwrap();

        assert_eq!(file_nodes.len(), 1);
        assert_eq!(file_nodes[0].id, file.id);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_file_without_parent_invalidates_root_file_nodes_cache() {
        let user = insert_test_user(None).await;
        let blob = insert_test_blob().await;

        assert!(get_file_nodes(&user, None).await.unwrap().is_empty());

        let file = insert_file(&user, None, &blob, &fake_name()).await.unwrap();

        let file_nodes = get_file_nodes(&user, None).await.unwrap();

        assert_eq!(file_nodes.len(), 1);
        assert_eq!(file_nodes[0].id, file.id);
    }
}
