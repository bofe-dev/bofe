use cached::{AsyncRedisCache, concurrent_cached};
use url::Url;
use uuid::Uuid;
use validator::{Validate, ValidateRegex, ValidationErrors};

use crate::config::FILE_CONFIG;
use crate::constants::{CACHE_PREFIX_GET_FILE_NODE_BY_ID, ERROR_ALREADY_EXISTS, ERROR_IS_INVALID, REGEX_FILE_NAME};
use crate::enums::FileNodeVisibility;
use crate::models::{Blob, FileNode, User};
use crate::params::{FolderParams, UpdateFileNodeParams};

use super::*;

pub(crate) async fn delete_file_node(file_node: &FileNode<'_>) -> sqlx::Result<bool> {
    let db_pool = crate::db_pool().await;

    if file_node.is_folder() {
        let user = file_node.user().await?;
        let child_file_nodes = get_file_nodes(&user, Some(file_node), Some(&user)).await;

        if let Ok(file_nodes) = child_file_nodes {
            futures::future::join_all(file_nodes.iter().map(|f| delete_file_node(f))).await;
        }

        sqlx::query!(
            "UPDATE file_nodes SET parent_id = NULL WHERE trashed_at IS NOT NULL AND parent_id = $1",
            file_node.id
        )
        .execute(db_pool)
        .await?;
    }

    sqlx::query!("DELETE FROM file_nodes WHERE id = $1", file_node.id)
        .execute(db_pool)
        .await?;

    delete_file_node_cache(file_node).await;

    Ok(true)
}

async fn delete_file_node_cache(file_node: &FileNode<'_>) {
    GET_FILE_NODE_BY_ID
        .cache_delete(CACHE_PREFIX_GET_FILE_NODE_BY_ID, &file_node.id)
        .await;
}

async fn file_node_name_exists(user: &User<'_>, parent: Option<&FileNode<'_>>, name: &str) -> bool {
    let db_pool = crate::db_pool().await;
    let parent_id = parent.map(|p| p.id);

    sqlx::query!(
        "SELECT id FROM file_nodes
        WHERE
            trashed_at IS NULL
            AND user_id = $1 AND (parent_id = $2 OR (parent_id IS NULL AND $2 IS NULL)) AND LOWER(name) = $3
        LIMIT 1",
        user.id,             // $1
        parent_id,           // $2
        name.to_lowercase()  // $3
    )
    .fetch_one(db_pool)
    .await
    .is_ok()
}

pub async fn file_node_is_trashed(file_node: &FileNode<'_>) -> bool {
    if file_node.trashed_at.is_some() {
        return true;
    }

    if let Some(parent_id) = file_node.parent_id {
        let db_pool = crate::db_pool().await;

        return sqlx::query!(
            "WITH RECURSIVE parents AS (
                SELECT id, parent_id, trashed_at FROM file_nodes WHERE id = $1
                UNION ALL
                SELECT f.id, f.parent_id, f.trashed_at FROM file_nodes as f, parents AS p WHERE f.id = p.parent_id
            ) SELECT id FROM parents WHERE trashed_at IS NOT NULL LIMIT 1",
            parent_id
        )
        .fetch_one(db_pool)
        .await
        .is_ok();
    }

    false
}

pub(crate) async fn get_file_nodes<'a>(
    user: &User<'_>,
    parent: Option<&FileNode<'_>>,
    target_user: Option<&User<'_>>,
) -> sqlx::Result<Vec<FileNode<'a>>> {
    if parent.is_some() && parent.map(|p| p.user_id) != Some(user.id) {
        return Err(sqlx::Error::InvalidArgument("parent".to_owned()));
    }

    let db_pool = crate::db_pool().await;
    let parent_id = parent.map(|p| p.id);
    let target_user_id = target_user.map(|u| u.id);

    sqlx::query_as!(
        FileNode,
        r#"SELECT
            id,
            user_id,
            parent_id,
            blob_id,
            name,
            visibility AS "visibility!: FileNodeVisibility",
            trashed_at,
            created_at,
            updated_at
        FROM file_nodes
        WHERE
            trashed_at IS NULL AND user_id = $1 AND (parent_id = $2 OR (parent_id IS NULL AND $2 IS NULL))
            AND CASE visibility WHEN 'public' THEN TRUE WHEN 'users' THEN $3::uuid IS NOT NULL ELSE user_id = $3 END
        ORDER BY CASE WHEN blob_id IS NULL THEN 0 ELSE 1 END ASC, name ASC"#,
        user.id,        // $1
        parent_id,      // $2
        target_user_id, // $3
    )
    .fetch_all(db_pool)
    .await
}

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
            trashed_at,
            created_at,
            updated_at
        FROM file_nodes AS f0
        WHERE (
            trashed_at IS NULL AND (parent_id IS NULL OR
                (WITH RECURSIVE parents AS (
                    SELECT id, parent_id, trashed_at FROM file_nodes WHERE id = f0.parent_id
                    UNION ALL
                    SELECT f1.id, f1.parent_id, f1.trashed_at FROM file_nodes as f1, parents AS p
                    WHERE f1.id = p.parent_id
                ) SELECT id FROM parents WHERE trashed_at IS NOT NULL LIMIT 1) IS NULL)
            ) AND id = $1 LIMIT 1"#,
        id, // $1
    )
    .fetch_one(db_pool)
    .await
}

pub(crate) async fn get_file_node_by_user_and_id<'a>(
    user: &User<'_>,
    id: Uuid,
    target_user: Option<&User<'_>>,
) -> sqlx::Result<FileNode<'a>> {
    let file_node = get_file_node_by_id(id).await?;

    if user.id != file_node.user_id || !file_node.is_visible_to(target_user) {
        return Err(sqlx::Error::RowNotFound);
    }

    Ok(file_node)
}

pub async fn get_file_by_id<'a>(id: Uuid) -> sqlx::Result<FileNode<'a>> {
    let file_node = get_file_node_by_id(id).await?;

    if file_node.is_folder() {
        return Err(sqlx::Error::RowNotFound);
    }

    Ok(file_node)
}

pub async fn get_file_url(
    user: Option<&User<'_>>,
    file_node: &FileNode<'_>,
    can_write: bool,
) -> anyhow::Result<Option<Url>> {
    Ok(if file_node.is_file() {
        let file_access = insert_file_access(user, file_node, can_write).await?;

        let file_url = FILE_CONFIG
            .base_url
            .join(&format!("{}?token={}", file_node.id, file_access.token))?;

        Some(file_url)
    } else {
        None
    })
}

pub async fn get_file_thumbnail_url(
    user: Option<&User<'_>>,
    file_node: &FileNode<'_>,
    width: u16,
    height: u16,
) -> anyhow::Result<Option<Url>> {
    Ok(if file_node.is_file() {
        let file_access = insert_file_access(user, file_node, false).await?;

        let file_url = FILE_CONFIG.base_url.join(&format!(
            "{}/thumbnail?token={}&width={width}&height={height}",
            file_node.id, file_access.token
        ))?;

        Some(file_url)
    } else {
        None
    })
}

pub(crate) async fn get_folder_by_id<'a>(id: Uuid) -> sqlx::Result<FileNode<'a>> {
    let file_node = get_file_node_by_id(id).await?;

    if file_node.is_file() {
        return Err(sqlx::Error::RowNotFound);
    }

    Ok(file_node)
}

pub(crate) async fn get_folder_by_user_and_id<'a>(
    user: &User<'_>,
    id: Uuid,
    target_user: Option<&User<'_>>,
) -> sqlx::Result<FileNode<'a>> {
    let file_node = get_file_node_by_user_and_id(user, id, target_user).await?;

    if file_node.is_file() {
        return Err(sqlx::Error::RowNotFound);
    }

    Ok(file_node)
}

pub(crate) async fn get_trashed_file_node_by_user_and_id<'a>(user: &User<'_>, id: Uuid) -> sqlx::Result<FileNode<'a>> {
    let db_pool = crate::db_pool().await;

    let file_node = sqlx::query_as!(
        FileNode,
        r#"SELECT
            id,
            user_id,
            parent_id,
            blob_id,
            name,
            visibility AS "visibility!: FileNodeVisibility",
            trashed_at,
            created_at,
            updated_at
        FROM file_nodes
        WHERE trashed_at IS NOT NULL AND id = $1 AND user_id = $2 LIMIT 1"#,
        id,      // $1
        user.id, // $2
    )
    .fetch_one(db_pool)
    .await?;

    Ok(file_node)
}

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

    sqlx::query_as!(
        FileNode,
        r#"INSERT INTO file_nodes (user_id, parent_id, blob_id, name, visibility) VALUES ($1, $2, $3, $4, $5) RETURNING
            id,
            user_id,
            parent_id,
            blob_id,
            name,
            visibility AS "visibility!: FileNodeVisibility",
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
    .or_validation_errors()
}

pub(crate) async fn insert_file<'a>(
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

pub(crate) async fn insert_folder<'a>(user: &User<'_>, params: FolderParams) -> ValidatorResult<FileNode<'a>> {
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

pub(crate) async fn move_file_node_to_trash(file_node: &FileNode<'_>) -> sqlx::Result<bool> {
    if file_node.is_trashed().await {
        return Err(sqlx::Error::RowNotFound);
    }

    let db_pool = crate::db_pool().await;

    sqlx::query!(
        "UPDATE file_nodes SET trashed_at = current_timestamp WHERE trashed_at IS NULL AND id = $1",
        file_node.id
    )
    .execute(db_pool)
    .await?;

    delete_file_node_cache(file_node).await;

    Ok(true)
}

pub(crate) async fn restore_file_node_from_trash(file_node: &FileNode<'_>) -> sqlx::Result<bool> {
    if !file_node.is_trashed().await {
        return Err(sqlx::Error::RowNotFound);
    }

    let db_pool = crate::db_pool().await;

    let parent = file_node.parent().await?;
    let parent_id = parent.as_ref().map(|p| p.id);
    let file_name = suggest_file_node_name(&file_node.user().await?, parent.as_ref(), &file_node.name).await;

    sqlx::query!(
        "UPDATE file_nodes SET trashed_at = NULL, parent_id = $2, name = $3 WHERE id = $1",
        file_node.id, // $1
        parent_id,    // $2
        file_name     // $3
    )
    .execute(db_pool)
    .await?;

    delete_file_node_cache(file_node).await;

    Ok(true)
}

async fn suggest_file_node_name(user: &User<'_>, parent: Option<&FileNode<'_>>, value: &str) -> String {
    let mut name_index = 1;
    let mut name = value.trim().to_owned();

    let (name_without_extension, extension) = value
        .split_once('.')
        .map(|(name, extension)| {
            (
                name,
                if !extension.is_empty() {
                    format!(".{extension}")
                } else {
                    extension.to_owned()
                },
            )
        })
        .unwrap_or_else(|| (value, String::new()));

    while file_node_name_exists(user, parent, &name).await {
        name = format!("{name_without_extension} ({name_index}){extension}");
        name_index += 1;
    }

    name.to_owned()
}

pub(crate) async fn update_file_node<'a>(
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
        r#"UPDATE file_nodes SET name = $2, visibility = $3 WHERE id = $1 RETURNING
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

#[cfg(test)]
mod tests {
    use crate::test_utils::*;

    use super::*;

    #[tokio::test(flavor = "multi_thread")]
    async fn delete_file_with_valid_params_returns_ok() {
        let file = insert_test_file().await;

        let result = delete_file_node(&file).await;

        assert!(result.is_ok());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn delete_folder_with_valid_params_returns_ok() {
        let folder = insert_test_folder(None).await;

        let result = delete_file_node(&folder).await;

        assert!(result.is_ok());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_file_nodes_with_valid_params_returns_ok() {
        let parent = insert_test_folder(None).await;
        let user = parent.user().await.unwrap();
        insert_test_folder(Some(&parent)).await;

        let result = get_file_nodes(&user, Some(&parent), Some(&user)).await;

        assert!(result.is_ok());

        let all_file_nodes = result.unwrap();

        assert_eq!(all_file_nodes.len(), 1);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_file_nodes_with_no_parent_returns_ok() {
        let folder = insert_test_folder(None).await;
        let user = folder.user().await.unwrap();

        let result = get_file_nodes(&user, None, Some(&user)).await;

        assert!(result.is_ok());

        let all_file_nodes = result.unwrap();

        assert_eq!(all_file_nodes.len(), 1);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_file_by_id_with_valid_params_returns_ok() {
        let file = insert_test_file().await;
        let user = file.user().await.unwrap();

        let result = get_file_by_id(file.id).await;

        let returned_file = result.unwrap();

        assert_eq!(returned_file.id, file.id);
        assert_eq!(returned_file.user_id, user.id);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_file_by_id_with_folder_id_returns_err() {
        let folder = insert_test_folder(None).await;

        let result = get_file_by_id(folder.id).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_folder_by_user_and_id_with_valid_params_returns_ok() {
        let folder = insert_test_folder(None).await;
        let user = folder.user().await.unwrap();

        let result = get_folder_by_user_and_id(&user, folder.id, Some(&user)).await;

        let returned_folder = result.unwrap();

        assert_eq!(returned_folder.id, folder.id);
        assert_eq!(returned_folder.user_id, user.id);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_folder_by_user_and_id_with_invalid_user_returns_err() {
        let user = insert_test_user(None).await;
        let folder = insert_test_folder(None).await;

        let result = get_folder_by_user_and_id(&user, folder.id, Some(&user)).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_trashed_file_node_by_user_and_id_with_valid_params_returns_ok() {
        let file_node = insert_test_file().await;
        let user = file_node.user().await.unwrap();

        let result = move_file_node_to_trash(&file_node).await;

        assert!(result.is_ok());

        let result = get_trashed_file_node_by_user_and_id(&user, file_node.id).await;

        assert!(result.is_ok());

        let trashed_file_node = result.unwrap();

        assert_eq!(trashed_file_node.id, file_node.id);
        assert!(trashed_file_node.trashed_at.is_some());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_trashed_file_node_by_user_and_id_with_invalid_user_returns_err() {
        let file_node = insert_test_file().await;
        let user = insert_test_user(None).await;

        let result = move_file_node_to_trash(&file_node).await;

        assert!(result.is_ok());

        let result = get_trashed_file_node_by_user_and_id(&user, file_node.id).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_trashed_file_node_by_user_and_id_with_not_trashed_file_node_id_returns_err() {
        let file_node = insert_test_file().await;
        let user = file_node.user().await.unwrap();

        let result = get_trashed_file_node_by_user_and_id(&user, file_node.id).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_file_with_valid_params_returns_ok() {
        let parent = insert_test_folder(None).await;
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
        let parent = insert_test_folder(None).await;
        let blob = insert_test_blob().await;
        let name = fake_name();

        let result = insert_file(&user, Some(parent.id), &blob, &name).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_folder_with_valid_params_returns_ok() {
        let parent = insert_test_folder(None).await;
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
        let parent = insert_test_folder(None).await;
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
    async fn move_file_node_to_trash_with_valid_params_returns_ok() {
        let file_node = insert_test_file().await;

        let result = move_file_node_to_trash(&file_node).await;

        assert!(result.is_ok());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn move_trashed_file_node_to_trash_returns_err() {
        let file_node = insert_test_file().await;
        let user = file_node.user().await.unwrap();

        let result = move_file_node_to_trash(&file_node).await;

        assert!(result.is_ok());

        let trashed_file_node = get_trashed_file_node_by_user_and_id(&user, file_node.id).await.unwrap();

        let result = move_file_node_to_trash(&trashed_file_node).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn restore_file_node_from_trash_with_valid_params_returns_ok() {
        let file_node = insert_test_file().await;
        let user = file_node.user().await.unwrap();

        let result = move_file_node_to_trash(&file_node).await;

        assert!(result.is_ok());

        let trashed_file_node = get_trashed_file_node_by_user_and_id(&user, file_node.id).await.unwrap();

        let result = restore_file_node_from_trash(&trashed_file_node).await;

        assert!(result.is_ok());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn restore_not_trashed_file_node_from_trash_returns_err() {
        let trashed_file_node = insert_test_file().await;

        let result = restore_file_node_from_trash(&trashed_file_node).await;

        assert!(result.is_err());
    }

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
}
