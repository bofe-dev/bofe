use itertools::Itertools;
use uuid::Uuid;
use validator::{Validate, ValidateRegex, ValidationErrors};

use crate::commands::OrSQLxError;
use crate::constants::{ERROR_ALREADY_EXISTS, ERROR_IS_INVALID, REGEX_FILE_NAME};
use crate::enums::FileNodeVisibility;
use crate::models::{Blob, FileNode};
use crate::params::UpdateFileNodeParams;

use super::{
    OrValidationErrors, ValidatorResult, delete_file_node_cache, delete_user_space_cache, file_node_name_exists,
    get_file_nodes, suggest_file_node_name, validate_label_ids,
};

pub async fn update_file_node<'a>(
    file_node: &FileNode<'_>,
    params: UpdateFileNodeParams,
) -> ValidatorResult<FileNode<'a>> {
    params.validate()?;

    let name = params.name.trim();
    let label_ids = params.label_ids.as_slice();

    if file_node.name == name
        && file_node.visibility == params.visibility
        && file_node.label_ids.as_slice() == label_ids
    {
        return Err(ValidationErrors::new());
    }

    let user = file_node.user().await.or_validation_errors()?;
    let parent = file_node.parent().await.or_validation_errors()?;

    let mut validator = ValidationErrors::new();

    if let Err(error) = validate_label_ids(&user, label_ids).await {
        validator.add("label_ids", error);
    }

    if file_node_name_exists(&user, Some(file_node), parent.as_ref(), name).await {
        validator.add("name", ERROR_ALREADY_EXISTS.clone());
    }

    if let Some(parent) = parent
        && !parent.visibility.is_allowed_for_child(params.visibility)
    {
        validator.add("visibility", ERROR_IS_INVALID.clone());
    }

    if !validator.is_empty() {
        return Err(validator);
    }

    let db_pool = crate::db_pool().await;

    let updated_file_node = sqlx::query_as!(
        FileNode,
        r#"UPDATE file_nodes SET name = $2, label_ids = $3, visibility = $4 WHERE id = $1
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
        file_node.id,           // $1
        name,                   // $2
        label_ids,              // $3
        params.visibility as _, // $4
    )
    .fetch_one(db_pool)
    .await
    .or_validation_errors()?;

    delete_file_node_cache(file_node).await;

    if updated_file_node.visibility != file_node.visibility {
        let _ = update_file_node_children_visibility(&updated_file_node).await;
    }

    Ok(updated_file_node)
}

pub async fn update_file_node_labels<'a>(file_node: &FileNode<'_>, label_ids: &[Uuid]) -> sqlx::Result<FileNode<'a>> {
    let label_ids: Vec<Uuid> = label_ids.iter().unique().copied().collect();

    if file_node.label_ids == label_ids {
        return Err(sqlx::error::Error::InvalidArgument("label_ids".to_owned()));
    }

    let user = file_node.user().await?;

    validate_label_ids(&user, &label_ids)
        .await
        .or_invalid_argument("label_ids")?;

    let db_pool = crate::db_pool().await;

    let updated_file_node = sqlx::query_as!(
        FileNode,
        r#"UPDATE file_nodes SET label_ids = $2 WHERE id = $1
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
        file_node.id, // $1
        &label_ids,   // $2
    )
    .fetch_one(db_pool)
    .await?;

    delete_file_node_cache(file_node).await;

    Ok(updated_file_node)
}

pub async fn update_file_node_name<'a>(file_node: &FileNode<'_>, name: &str) -> sqlx::Result<FileNode<'a>> {
    let user = file_node.user().await?;
    let parent = file_node.parent().await?;

    if !name.validate_regex(REGEX_FILE_NAME.clone())
        || file_node_name_exists(&user, Some(file_node), parent.as_ref(), name).await
    {
        return Err(sqlx::Error::InvalidArgument("name".to_owned()));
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
            label_ids,
            visibility AS "visibility!: FileNodeVisibility",
            is_file,
            is_folder,
            trashed_at,
            created_at,
            updated_at"#,
        file_node.id, // $1
        name.trim(),  // $2
    )
    .fetch_one(db_pool)
    .await?;

    delete_file_node_cache(file_node).await;

    Ok(updated_file_node)
}

pub async fn update_file_node_parent<'a>(
    file_node: &FileNode<'_>,
    parent: Option<&FileNode<'_>>,
) -> sqlx::Result<FileNode<'a>> {
    let parent_id = parent.map(|parent| parent.id);

    if file_node.parent_id == parent_id {
        return Err(sqlx::Error::InvalidArgument("parent_id".to_owned()));
    }

    let db_pool = crate::db_pool().await;
    let mut visibility = file_node.visibility;

    if let Some(parent) = parent {
        if file_node.user_id != parent.user_id
            || !parent.is_folder
            || (file_node.is_folder
                && (file_node.id == parent.id
                    || Some(file_node.id) == parent.parent_id
                    || sqlx::query!(
                        "WITH RECURSIVE parents AS (
                            SELECT id, parent_id FROM file_nodes WHERE id = $2 AND is_folder
                            UNION ALL
                            SELECT f.id, f.parent_id FROM file_nodes as f, parents AS p
                            WHERE f.id = p.parent_id AND f.is_folder
                        ) SELECT id FROM parents WHERE id = $1 LIMIT 1",
                        file_node.id, // $1
                        parent.id,    // $2
                    )
                    .fetch_one(db_pool)
                    .await
                    .is_ok()))
        {
            return Err(sqlx::Error::InvalidArgument("parent_id".to_owned()));
        }

        if !parent.visibility.is_allowed_for_child(visibility) {
            visibility = parent.visibility;
        }
    }

    let file_name = suggest_file_node_name(&file_node.user().await?, parent, &file_node.name).await;

    let updated_file_node = sqlx::query_as!(
        FileNode,
        r#"UPDATE file_nodes SET parent_id = $2, name = $3, visibility = $4 WHERE id = $1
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
        file_node.id,    // $1
        parent_id,       // $2
        file_name,       // $3
        visibility as _, // $4
    )
    .fetch_one(db_pool)
    .await?;

    delete_file_node_cache(file_node).await;
    delete_file_node_cache(&updated_file_node).await;

    if updated_file_node.visibility != file_node.visibility {
        let _ = update_file_node_children_visibility(&updated_file_node).await;
    }

    Ok(updated_file_node)
}

pub async fn update_file_node_visibility<'a>(
    file_node: &FileNode<'_>,
    visibility: FileNodeVisibility,
) -> sqlx::Result<FileNode<'a>> {
    if file_node.visibility == visibility {
        return Err(sqlx::Error::InvalidArgument("visibility".to_owned()));
    }

    if let Some(parent) = file_node.parent().await?
        && !parent.visibility.is_allowed_for_child(visibility)
    {
        return Err(sqlx::Error::InvalidArgument("visibility".to_owned()));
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
            label_ids,
            visibility AS "visibility!: FileNodeVisibility",
            is_file,
            is_folder,
            trashed_at,
            created_at,
            updated_at"#,
        file_node.id,    // $1
        visibility as _, // $2
    )
    .fetch_one(db_pool)
    .await?;

    delete_file_node_cache(file_node).await;

    let _ = update_file_node_children_visibility(&updated_file_node).await;

    Ok(updated_file_node)
}

async fn update_file_node_children_visibility(file_node: &FileNode<'_>) -> sqlx::Result<()> {
    if file_node.is_file {
        return Ok(());
    }

    let user = file_node.user().await?;
    let child_file_nodes = get_file_nodes(&user, Some(file_node)).await;

    if let Ok(file_nodes) = child_file_nodes {
        futures::future::join_all(file_nodes.iter().map(|f| async {
            if !file_node.visibility.is_allowed_for_child(f.visibility) {
                let _ = update_file_node_visibility(f, file_node.visibility).await;
            }
        }))
        .await;
    }

    Ok(())
}

pub async fn update_file_blob<'a>(file_node: &FileNode<'_>, blob: &Blob<'_>) -> sqlx::Result<FileNode<'a>> {
    if file_node.is_folder || file_node.blob_id == Some(blob.id) {
        return Err(sqlx::Error::InvalidArgument("Could not update file".to_owned()));
    }

    let db_pool = crate::db_pool().await;

    let updated_file_node = sqlx::query_as!(
        FileNode,
        r#"UPDATE file_nodes SET blob_id = $2 WHERE id = $1 AND is_folder IS FALSE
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
        file_node.id, // $1
        blob.id,      // $2
    )
    .fetch_one(db_pool)
    .await?;

    let user = file_node.user().await?;

    delete_file_node_cache(file_node).await;
    delete_user_space_cache(&user).await;

    crate::jobs_storage().await.push_usage_billing_changed(&user).await;

    Ok(updated_file_node)
}

#[cfg(test)]
mod tests {
    use crate::commands::insert_file;
    use crate::test_utils::{
        fake_file_node_visibility, fake_name, insert_test_blob, insert_test_file, insert_test_folder,
        insert_test_label, insert_test_labels, insert_test_user,
    };

    use super::*;

    #[tokio::test(flavor = "multi_thread")]
    async fn update_file_node_with_valid_params_returns_ok() {
        let file_node = insert_test_folder(None, None).await;
        let name = fake_name();
        let visibility = fake_file_node_visibility();

        let result = update_file_node(
            &file_node,
            UpdateFileNodeParams {
                name: name.clone(),
                visibility,
                label_ids: vec![],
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
        let file_node = insert_test_folder(None, None).await;
        let visibility = fake_file_node_visibility();

        let result = update_file_node(
            &file_node,
            UpdateFileNodeParams {
                name: String::new(),
                visibility,
                label_ids: vec![],
            },
        )
        .await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn update_file_node_name_with_valid_params_returns_ok() {
        let file_node = insert_test_folder(None, None).await;
        let name = fake_name();

        let result = update_file_node_name(&file_node, &name).await;

        assert!(result.is_ok());

        let updated_file_node = result.unwrap();

        assert_eq!(updated_file_node.id, file_node.id);
        assert_eq!(updated_file_node.name, name);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn update_file_node_name_with_empty_name_returns_err() {
        let file_node = insert_test_folder(None, None).await;

        let result = update_file_node_name(&file_node, "").await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn update_file_node_parent_with_valid_params_returns_ok() {
        let file_node = insert_test_file(None).await;
        let user = file_node.user().await.unwrap();
        let parent = insert_test_folder(Some(&user), None).await;

        let result = update_file_node_parent(&file_node, Some(&parent)).await;

        assert!(result.is_ok());

        let updated_file_node = result.unwrap();

        assert_eq!(updated_file_node.id, file_node.id);
        assert_eq!(updated_file_node.parent_id, Some(parent.id));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn update_file_node_parent_with_invalid_parent_returns_err() {
        let file_node = insert_test_file(None).await;
        let parent = insert_test_folder(None, None).await;

        let result = update_file_node_parent(&file_node, Some(&parent)).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn update_file_node_visibility_with_valid_params_returns_ok() {
        let file_node = insert_test_folder(None, None).await;

        let visibility = loop {
            let vis = fake_file_node_visibility();

            if vis != file_node.visibility {
                break vis;
            }
        };

        let result = update_file_node_visibility(&file_node, visibility).await;

        assert!(result.is_ok());

        let updated_file_node = result.unwrap();

        assert_eq!(updated_file_node.id, file_node.id);
        assert_eq!(updated_file_node.visibility, visibility);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn update_file_node_parent_invalidates_old_and_new_parent_file_nodes_caches() {
        let parent = insert_test_folder(None, None).await;
        let user = parent.user().await.unwrap();
        let new_parent = insert_test_folder(Some(&user), None).await;
        let blob = insert_test_blob().await;
        let file = insert_file(&user, Some(parent.id), &blob, &fake_name()).await.unwrap();

        assert!(
            get_file_nodes(&user, Some(&parent))
                .await
                .unwrap()
                .iter()
                .any(|f| f.id == file.id)
        );
        assert!(get_file_nodes(&user, Some(&new_parent)).await.unwrap().is_empty());

        update_file_node_parent(&file, Some(&new_parent)).await.unwrap();

        assert!(
            !get_file_nodes(&user, Some(&parent))
                .await
                .unwrap()
                .iter()
                .any(|f| f.id == file.id)
        );
        assert!(
            get_file_nodes(&user, Some(&new_parent))
                .await
                .unwrap()
                .iter()
                .any(|f| f.id == file.id)
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn update_file_node_parent_to_root_invalidates_root_file_nodes_cache() {
        let parent = insert_test_folder(None, None).await;
        let user = parent.user().await.unwrap();
        let blob = insert_test_blob().await;
        let file = insert_file(&user, Some(parent.id), &blob, &fake_name()).await.unwrap();

        assert!(
            !get_file_nodes(&user, None)
                .await
                .unwrap()
                .iter()
                .any(|f| f.id == file.id)
        );

        update_file_node_parent(&file, None).await.unwrap();

        assert!(
            get_file_nodes(&user, None)
                .await
                .unwrap()
                .iter()
                .any(|f| f.id == file.id)
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn update_file_node_with_label_ids_returns_ok() {
        let file_node = insert_test_folder(None, None).await;
        let user = file_node.user().await.unwrap();
        let label = insert_test_label(Some(&user)).await;
        let label_ids = vec![label.id];

        let result = update_file_node(
            &file_node,
            UpdateFileNodeParams {
                name: file_node.name.to_string(),
                label_ids: label_ids.clone(),
                visibility: file_node.visibility,
            },
        )
        .await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap().label_ids, label_ids);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn update_file_node_with_other_users_label_id_returns_err() {
        let file_node = insert_test_folder(None, None).await;
        let other_user = insert_test_user(None).await;
        let label = insert_test_label(Some(&other_user)).await;

        let result = update_file_node(
            &file_node,
            UpdateFileNodeParams {
                name: file_node.name.to_string(),
                label_ids: vec![label.id],
                visibility: file_node.visibility,
            },
        )
        .await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn update_file_node_labels_with_valid_label_ids_returns_ok() {
        let file_node = insert_test_folder(None, None).await;
        let user = file_node.user().await.unwrap();
        let labels = insert_test_labels(Some(&user), 2).await;
        let label_ids: Vec<Uuid> = labels.iter().map(|label| label.id).collect();

        let result = update_file_node_labels(&file_node, &label_ids).await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap().label_ids, label_ids);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn update_file_node_labels_with_other_users_label_id_returns_err() {
        let file_node = insert_test_folder(None, None).await;
        let other_user = insert_test_user(None).await;
        let label = insert_test_label(Some(&other_user)).await;

        let result = update_file_node_labels(&file_node, &[label.id]).await;

        assert!(result.is_err());
    }
}
