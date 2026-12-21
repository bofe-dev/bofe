use itertools::Itertools;
use uuid::Uuid;
use validator::{Validate, ValidateRegex, ValidationErrors};

use crate::constants::{ERROR_IS_INVALID, REGEX_FILE_NAME};
use crate::enums::FileNodeVisibility;
use crate::models::{Blob, FileNode, User};
use crate::params::FolderParams;

use super::{
    OrValidationErrors, ValidationErrorsExt, ValidatorResult, delete_file_node_cache, delete_user_space_cache,
    get_folder_by_user_and_id, suggest_file_node_name, validate_label_ids,
};

async fn insert_file_node<'a>(
    user: &User<'_>,
    parent: Option<&FileNode<'_>>,
    blob: Option<&Blob<'_>>,
    name: &str,
    visibility: FileNodeVisibility,
    label_ids: &[Uuid],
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
    let label_ids: Vec<Uuid> = label_ids.iter().unique().copied().collect();

    let file_node = sqlx::query_as!(
        FileNode,
        r#"INSERT INTO file_nodes (user_id, parent_id, blob_id, name, label_ids, visibility)
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING
            id,
            user_id,
            parent_id,
            blob_id,
            name,
            label_ids,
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
        &label_ids,      // $5
        visibility as _, // $6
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

    insert_file_node(user, parent, Some(blob), name, visibility, &[]).await
}

pub async fn insert_folder<'a>(user: &User<'_>, params: FolderParams) -> ValidatorResult<FileNode<'a>> {
    params.validate()?;

    let mut validator = ValidationErrors::new();

    if let Err(error) = validate_label_ids(user, &params.label_ids).await {
        validator.add("label_ids", error);
    }

    let parent = if let Some(parent_id) = params.parent_id {
        if let Ok(parent) = get_folder_by_user_and_id(user, parent_id, Some(user)).await {
            Some(parent)
        } else {
            validator.add("parent_id", ERROR_IS_INVALID.clone());

            None
        }
    } else {
        None
    };

    if !validator.is_empty() {
        return Err(validator);
    }

    insert_file_node(
        user,
        parent.as_ref(),
        None,
        &params.name,
        params.visibility,
        &params.label_ids,
    )
    .await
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
                label_ids: vec![],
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
                label_ids: vec![],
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
                label_ids: vec![],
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

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_folder_with_valid_label_ids_returns_ok() {
        let user = insert_test_user(None).await;
        let label_ids: Vec<Uuid> = insert_test_labels(Some(&user), 2)
            .await
            .into_iter()
            .map(|label| label.id)
            .collect();

        let result = insert_folder(
            &user,
            FolderParams {
                parent_id: None,
                name: fake_name(),
                label_ids: label_ids.clone(),
                visibility: fake_file_node_visibility(),
            },
        )
        .await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap().label_ids, label_ids);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_folder_with_other_users_label_id_returns_err() {
        let user = insert_test_user(None).await;
        let other_user = insert_test_user(None).await;
        let label = insert_test_label(Some(&other_user)).await;

        let result = insert_folder(
            &user,
            FolderParams {
                parent_id: None,
                name: fake_name(),
                label_ids: vec![label.id],
                visibility: fake_file_node_visibility(),
            },
        )
        .await;

        assert!(result.is_err());
    }
}
