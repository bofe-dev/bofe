use cached::{AsyncRedisCache, concurrent_cached};
use uuid::Uuid;

use crate::constants::CACHE_PREFIX_FILE_NODE_IS_TRASHED;
use crate::enums::FileNodeVisibility;
use crate::models::{FileNode, User};

use super::{delete_file_node, delete_file_node_cache, redis_cache_store, suggest_file_node_name};

pub async fn empty_trash(user: &User<'_>) -> sqlx::Result<bool> {
    let trashed_file_nodes = get_trashed_file_nodes(user).await?;

    futures::future::join_all(trashed_file_nodes.iter().map(|file_node| delete_file_node(file_node))).await;

    Ok(true)
}

#[concurrent_cached(
    map_error = r##"|_| sqlx::Error::RowNotFound"##,
    convert = r#"{ file_node.id }"#,
    ty = "AsyncRedisCache<Uuid, bool>",
    create = r##"{ redis_cache_store(CACHE_PREFIX_FILE_NODE_IS_TRASHED).await }"##
)]
pub async fn file_node_is_trashed(file_node: &FileNode<'_>) -> sqlx::Result<bool> {
    if file_node.trashed_at.is_some() {
        return Ok(true);
    }

    if let Some(parent_id) = file_node.parent_id {
        let db_pool = crate::db_pool().await;

        return sqlx::query!(
            "WITH RECURSIVE parents AS (
                SELECT id, parent_id, trashed_at FROM file_nodes WHERE id = $1
                UNION ALL
                SELECT f.id, f.parent_id, f.trashed_at FROM file_nodes as f, parents AS p
                WHERE f.id = p.parent_id AND f.is_folder
            ) SELECT id FROM parents WHERE trashed_at IS NOT NULL LIMIT 1",
            parent_id
        )
        .fetch_one(db_pool)
        .await
        .map(|record| record.id.is_some());
    }

    Ok(false)
}

pub(crate) async fn get_trashed_file_nodes<'a>(user: &User<'_>) -> sqlx::Result<Vec<FileNode<'a>>> {
    let db_pool = crate::db_pool().await;

    sqlx::query_as!(
        FileNode,
        r#"SELECT
            id,
            user_id,
            parent_id,
            blob_id,
            name,
            is_folder,
            visibility AS "visibility!: FileNodeVisibility",
            trashed_at,
            created_at,
            updated_at
        FROM file_nodes
        WHERE trashed_at IS NOT NULL AND user_id = $1
        ORDER BY is_folder DESC, name ASC"#,
        user.id, // $1
    )
    .fetch_all(db_pool)
    .await
}

pub(crate) async fn get_trashed_file_node_by_id<'a>(id: Uuid) -> sqlx::Result<FileNode<'a>> {
    let db_pool = crate::db_pool().await;

    let file_node = sqlx::query_as!(
        FileNode,
        r#"SELECT
            id,
            user_id,
            parent_id,
            blob_id,
            name,
            is_folder,
            visibility AS "visibility!: FileNodeVisibility",
            trashed_at,
            created_at,
            updated_at
        FROM file_nodes
        WHERE trashed_at IS NOT NULL AND id = $1 LIMIT 1"#,
        id, // $1
    )
    .fetch_one(db_pool)
    .await?;

    Ok(file_node)
}

pub async fn get_trashed_file_by_id<'a>(id: Uuid) -> sqlx::Result<FileNode<'a>> {
    let file_node = get_trashed_file_node_by_id(id).await?;

    if file_node.is_folder {
        return Err(sqlx::Error::RowNotFound);
    }

    Ok(file_node)
}

pub async fn move_file_node_to_trash<'a>(file_node: &FileNode<'_>) -> sqlx::Result<FileNode<'a>> {
    if file_node.is_trashed().await? {
        return Err(sqlx::Error::RowNotFound);
    }

    let db_pool = crate::db_pool().await;

    let trashed_file_node = sqlx::query_as!(
        FileNode,
        r#"UPDATE file_nodes SET trashed_at = current_timestamp WHERE trashed_at IS NULL AND id = $1
        RETURNING
            id,
            user_id,
            parent_id,
            blob_id,
            name,
            is_folder,
            visibility AS "visibility!: FileNodeVisibility",
            trashed_at,
            created_at,
            updated_at"#,
        file_node.id // $1
    )
    .fetch_one(db_pool)
    .await?;

    delete_file_node_cache(file_node).await;

    Ok(trashed_file_node)
}

pub async fn restore_file_node_from_trash<'a>(file_node: &FileNode<'_>) -> sqlx::Result<FileNode<'a>> {
    if !file_node.is_trashed().await? {
        return Err(sqlx::Error::RowNotFound);
    }

    let db_pool = crate::db_pool().await;

    let parent = file_node.parent().await?;
    let parent_id = parent.as_ref().map(|p| p.id);
    let file_name = suggest_file_node_name(&file_node.user().await?, parent.as_ref(), &file_node.name).await;

    let restored_file_node = sqlx::query_as!(
        FileNode,
        r#"UPDATE file_nodes SET trashed_at = NULL, parent_id = $2, name = $3 WHERE id = $1
        RETURNING
            id,
            user_id,
            parent_id,
            blob_id,
            name,
            is_folder,
            visibility AS "visibility!: FileNodeVisibility",
            trashed_at,
            created_at,
            updated_at"#,
        file_node.id, // $1
        parent_id,    // $2
        file_name     // $3
    )
    .fetch_one(db_pool)
    .await?;

    delete_file_node_cache(file_node).await;

    Ok(restored_file_node)
}

#[cfg(test)]
mod tests {
    use crate::test_utils::{insert_test_file, insert_test_folder, insert_test_user};

    use super::*;

    #[tokio::test(flavor = "multi_thread")]
    async fn get_trashed_file_nodes_with_valid_params_returns_ok() {
        let folder = insert_test_folder(None, None).await;
        let user = folder.user().await.unwrap();

        let result = move_file_node_to_trash(&folder).await;

        assert!(result.is_ok());

        let result = get_trashed_file_nodes(&user).await;

        assert!(result.is_ok());

        let all_file_nodes = result.unwrap();

        assert_eq!(all_file_nodes.len(), 1);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_trashed_file_node_by_user_and_id_with_valid_params_returns_ok() {
        let file_node = insert_test_file(None).await;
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
        let file_node = insert_test_file(None).await;
        let user = insert_test_user(None).await;

        let result = move_file_node_to_trash(&file_node).await;

        assert!(result.is_ok());

        let result = get_trashed_file_node_by_user_and_id(&user, file_node.id).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_trashed_file_node_by_user_and_id_with_not_trashed_file_node_id_returns_err() {
        let file_node = insert_test_file(None).await;
        let user = file_node.user().await.unwrap();

        let result = get_trashed_file_node_by_user_and_id(&user, file_node.id).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn move_file_node_to_trash_with_valid_params_returns_ok() {
        let file_node = insert_test_file(None).await;

        let result = move_file_node_to_trash(&file_node).await;

        assert!(result.is_ok());

        let trashed_file_node = result.unwrap();

        assert_eq!(trashed_file_node.id, file_node.id);
        assert!(trashed_file_node.trashed_at.is_some());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn move_trashed_file_node_to_trash_returns_err() {
        let file_node = insert_test_file(None).await;
        let user = file_node.user().await.unwrap();

        let result = move_file_node_to_trash(&file_node).await;

        assert!(result.is_ok());

        let trashed_file_node = get_trashed_file_node_by_user_and_id(&user, file_node.id).await.unwrap();

        let result = move_file_node_to_trash(&trashed_file_node).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn restore_file_node_from_trash_with_valid_params_returns_ok() {
        let file_node = insert_test_file(None).await;
        let user = file_node.user().await.unwrap();

        let result = move_file_node_to_trash(&file_node).await;

        assert!(result.is_ok());

        let trashed_file_node = get_trashed_file_node_by_user_and_id(&user, file_node.id).await.unwrap();

        let result = restore_file_node_from_trash(&trashed_file_node).await;

        assert!(result.is_ok());

        let restored_file_node = result.unwrap();

        assert_eq!(restored_file_node.id, file_node.id);
        assert!(restored_file_node.trashed_at.is_none());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn restore_not_trashed_file_node_from_trash_returns_err() {
        let trashed_file_node = insert_test_file(None).await;

        let result = restore_file_node_from_trash(&trashed_file_node).await;

        assert!(result.is_err());
    }
}
