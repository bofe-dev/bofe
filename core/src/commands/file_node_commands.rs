use cached::{AsyncRedisCache, concurrent_cached};
use uuid::Uuid;
use validator::{Validate, ValidateRegex, ValidationErrors};

use crate::constants::{CACHE_PREFIX_GET_FILE_NODE_BY_ID, ERROR_IS_INVALID, REGEX_FILE_NAME};
use crate::enums::FileNodeVisibility;
use crate::models::{Blob, FileNode, User};
use crate::params::FolderParams;

use super::{OrValidationErrors, ValidationErrorsExt, ValidatorResult, redis_cache_store};

#[concurrent_cached(
    map_error = r##"|_| sqlx::Error::RowNotFound"##,
    ty = "AsyncRedisCache<Uuid, FileNode>",
    create = r##"{ redis_cache_store(CACHE_PREFIX_GET_FILE_NODE_BY_ID).await }"##
)]
async fn get_file_node_by_id<'a>(id: Uuid) -> sqlx::Result<FileNode<'a>> {
    let db_pool = crate::db_pool().await;

    sqlx::query_as!(
        FileNode,
        r#"SELECT
            id,
            user_id,
            parent_id,
            blob_id,
            name,
            visibility AS "visibility!: FileNodeVisibility",
            created_at,
            updated_at
        FROM file_nodes WHERE id = $1 LIMIT 1"#,
        id, // $1
    )
    .fetch_one(db_pool)
    .await
}

pub async fn get_folder_by_id<'a>(id: Uuid) -> sqlx::Result<FileNode<'a>> {
    let file_node = get_file_node_by_id(id).await?;

    if file_node.blob_id.is_some() {
        return Err(sqlx::Error::RowNotFound);
    }

    Ok(file_node)
}

async fn get_folder_by_user_and_id<'a>(user: &User<'_>, id: Uuid) -> sqlx::Result<FileNode<'a>> {
    let file_node = get_folder_by_id(id).await?;

    if user.id != file_node.user_id {
        return Err(sqlx::Error::RowNotFound);
    }

    Ok(file_node)
}
async fn insert_file_node<'a>(
    user: &User<'_>,
    parent_id: Option<Uuid>,
    blob: Option<&Blob<'_>>,
    name: &str,
    visibility: FileNodeVisibility,
) -> ValidatorResult<FileNode<'a>> {
    let parent_id = if let Some(parent_id) = parent_id {
        Some(
            get_folder_by_user_and_id(user, parent_id)
                .await
                .or_validation_errors_with("parent_id", ERROR_IS_INVALID.clone())?
                .id,
        )
    } else {
        None
    };

    let db_pool = crate::db_pool().await;

    let blob_id = blob.map(|b| b.id);
    let name = name.trim();

    sqlx::query_as!(
        FileNode,
        r#"INSERT INTO file_nodes (user_id, parent_id, blob_id, name, visibility) VALUES ($1, $2, $3, $4, $5) RETURNING
            id,
            user_id,
            parent_id,
            blob_id,
            name,
            visibility AS "visibility!: FileNodeVisibility",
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
    .or_validation_errors()
}

pub async fn insert_file<'a>(
    user: &User<'_>,
    parent_id: Option<Uuid>,
    blob: &Blob<'_>,
    name: &str,
) -> ValidatorResult<FileNode<'a>> {
    if !name.validate_regex(REGEX_FILE_NAME.clone()) {
        return Err(ValidationErrors::with("name", ERROR_IS_INVALID.clone()));
    }

    insert_file_node(user, parent_id, Some(blob), name, FileNodeVisibility::default()).await
}

pub async fn insert_folder<'a>(user: &User<'_>, params: FolderParams) -> ValidatorResult<FileNode<'a>> {
    params.validate()?;

    insert_file_node(user, params.parent_id, None, &params.name, params.visibility).await
}

#[cfg(test)]
mod tests {
    use crate::test_utils::*;

    use super::*;

    #[tokio::test(flavor = "multi_thread")]
    async fn get_folder_by_user_and_id_with_valid_id_returns_ok() {
        let folder = insert_test_folder().await;
        let user = folder.user().await.unwrap();

        let result = get_folder_by_user_and_id(&user, folder.id).await;

        let returned_folder = result.unwrap();

        assert_eq!(returned_folder.id, folder.id);
        assert_eq!(returned_folder.user_id, user.id);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_folder_by_user_and_id_with_invalid_user_returns_err() {
        let user = insert_test_user(None).await;
        let folder = insert_test_folder().await;

        let result = get_folder_by_user_and_id(&user, folder.id).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_file_with_valid_params_returns_ok() {
        let parent = insert_test_folder().await;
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
        let parent = insert_test_folder().await;
        let blob = insert_test_blob().await;
        let name = fake_name();

        let result = insert_file(&user, Some(parent.id), &blob, &name).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_folder_with_valid_params_returns_ok() {
        let parent = insert_test_folder().await;
        let user = parent.user().await.unwrap();
        let name = fake_name();
        let visibility = fake_file_node_visibility();

        let result = insert_folder(
            &user,
            FolderParams {
                parent_id: Some(parent.id),
                name: name.clone(),
                visibility,
            },
        )
        .await;

        assert!(result.is_ok());

        let folder = result.unwrap();

        assert_eq!(folder.user_id, user.id);
        assert_eq!(folder.parent_id, Some(parent.id));
        assert_eq!(folder.name, name);
        assert_eq!(folder.visibility, visibility);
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
        let parent = insert_test_folder().await;
        let name = fake_name();
        let visibility = fake_file_node_visibility();

        let result = insert_folder(
            &user,
            FolderParams {
                parent_id: Some(parent.id),
                name,
                visibility,
            },
        )
        .await;

        assert!(result.is_err());
    }
}
