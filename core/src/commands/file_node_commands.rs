use cached::{AsyncRedisCache, concurrent_cached};
use url::Url;
use uuid::Uuid;

use crate::config::API_CONFIG;
use crate::constants::*;
use crate::enums::FileNodeVisibility;
use crate::models::{FileNode, User};

use super::{AsyncRedisCacheExt, FILE_NODE_IS_TRASHED, delete_user_space_cache, redis_cache_store};

fn cache_key_get_file_nodes(user_id: Uuid, parent_id: Option<Uuid>) -> String {
    format!("{}:{}", user_id, parent_id.map(|id| id.to_string()).unwrap_or_default(),)
}

pub(crate) async fn delete_file_node(file_node: &FileNode<'_>) -> sqlx::Result<bool> {
    let db_pool = crate::db_pool().await;

    let user = file_node.user().await?;

    if file_node.is_folder {
        let child_file_nodes = get_file_nodes(&user, Some(file_node)).await;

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
    delete_user_space_cache(&user).await;

    if file_node.is_file {
        crate::jobs_storage()
            .await
            .push_usage_billing_changed(&file_node.user().await?)
            .await;
    }

    Ok(true)
}

pub(crate) async fn delete_file_node_cache(file_node: &FileNode<'_>) {
    tokio::join!(
        FILE_NODE_IS_TRASHED.cache_delete(CACHE_PREFIX_FILE_NODE_IS_TRASHED, &file_node.id),
        async {
            let cache_key = cache_key_get_file_nodes(file_node.user_id, file_node.parent_id);
            GET_FILE_NODES
                .cache_delete(CACHE_PREFIX_GET_FILE_NODES, &cache_key)
                .await;
        },
        GET_FILE_NODE_BY_ID.cache_delete(CACHE_PREFIX_GET_FILE_NODE_BY_ID, &file_node.id),
    );
}

pub(crate) async fn file_node_name_exists(
    user: &User<'_>,
    file_node: Option<&FileNode<'_>>,
    parent: Option<&FileNode<'_>>,
    name: &str,
) -> bool {
    let db_pool = crate::db_pool().await;
    let file_node_id = file_node.map(|f| f.id);
    let parent_id = parent.map(|p| p.id);

    sqlx::query!(
        "SELECT id FROM file_nodes
        WHERE
            trashed_at IS NULL
            AND user_id = $1 AND id IS DISTINCT FROM $2
            AND parent_id IS NOT DISTINCT FROM $3 AND name = $4::citext
        LIMIT 1",
        user.id,      // $1
        file_node_id, // $2
        parent_id,    // $3
        name          // $4
    )
    .fetch_optional(db_pool)
    .await
    .is_ok_and(|record| record.is_some())
}

#[concurrent_cached(
    map_error = r##"|_| sqlx::Error::RowNotFound"##,
    convert = r#"{ cache_key_get_file_nodes(user.id, parent.map(|p| p.id)) }"#,
    ty = "AsyncRedisCache<String, Vec<FileNode>>",
    create = r##"{ redis_cache_store(CACHE_PREFIX_GET_FILE_NODES).await }"##
)]
pub(crate) async fn get_file_nodes<'a>(
    user: &User<'_>,
    parent: Option<&FileNode<'_>>,
) -> sqlx::Result<Vec<FileNode<'a>>> {
    if parent.is_some() && parent.map(|p| p.user_id) != Some(user.id) {
        return Err(sqlx::Error::InvalidArgument("parent".to_owned()));
    }

    let db_pool = crate::db_pool().await;
    let parent_id = parent.map(|p| p.id);

    sqlx::query_as!(
        FileNode,
        r#"SELECT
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
            updated_at
        FROM file_nodes
        WHERE trashed_at IS NULL AND user_id = $1 AND (parent_id = $2 OR (parent_id IS NULL AND $2 IS NULL))
        ORDER BY is_folder DESC, name ASC"#,
        user.id,   // $1
        parent_id, // $2
    )
    .fetch_all(db_pool)
    .await
}

pub(crate) async fn get_file_nodes_for_target_user<'a>(
    user: &User<'_>,
    parent: Option<&FileNode<'_>>,
    target_user: Option<&User<'_>>,
    skip_private: bool,
) -> sqlx::Result<Vec<FileNode<'a>>> {
    Ok(get_file_nodes(user, parent)
        .await?
        .into_iter()
        .filter(|file_node| {
            file_node.is_visible_to(target_user)
                && (file_node.visibility != FileNodeVisibility::Private || !skip_private)
        })
        .collect())
}

pub(crate) async fn get_file_nodes_search<'a>(user: &User<'_>, query: &str) -> sqlx::Result<Vec<FileNode<'a>>> {
    let query = query.trim();

    if query.is_empty() {
        return Ok(vec![]);
    }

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
            is_file,
            is_folder,
            trashed_at,
            created_at,
            updated_at
        FROM file_nodes AS f0
        WHERE (
            trashed_at IS NULL AND (parent_id IS NULL OR
                (WITH RECURSIVE parents AS (
                    SELECT id, parent_id, trashed_at FROM file_nodes WHERE id = f0.parent_id AND is_folder
                    UNION ALL
                    SELECT f1.id, f1.parent_id, f1.trashed_at FROM file_nodes as f1, parents AS p
                    WHERE f1.id = p.parent_id AND f1.is_folder
                ) SELECT id FROM parents WHERE trashed_at IS NOT NULL LIMIT 1) IS NULL)
            ) AND user_id = $1 AND (search @@ websearch_to_tsquery('english', $2) OR name ilike '%'||$2||'%')
        ORDER BY is_folder DESC, ts_rank(search, websearch_to_tsquery('english', $2)) DESC, name ASC"#,
        user.id, // $1
        query,   // $2
    )
    .fetch_all(db_pool)
    .await
}

#[concurrent_cached(
    map_error = r##"|_| sqlx::Error::RowNotFound"##,
    ty = "AsyncRedisCache<Uuid, FileNode>",
    create = r##"{ redis_cache_store(CACHE_PREFIX_GET_FILE_NODE_BY_ID).await }"##
)]
pub(crate) async fn get_file_node_by_id<'a>(id: Uuid) -> sqlx::Result<FileNode<'a>> {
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
            is_file,
            is_folder,
            trashed_at,
            created_at,
            updated_at
        FROM file_nodes AS f0
        WHERE (
            trashed_at IS NULL AND (parent_id IS NULL OR
                (WITH RECURSIVE parents AS (
                    SELECT id, parent_id, trashed_at FROM file_nodes WHERE id = f0.parent_id AND is_folder
                    UNION ALL
                    SELECT f1.id, f1.parent_id, f1.trashed_at FROM file_nodes as f1, parents AS p
                    WHERE f1.id = p.parent_id AND f1.is_folder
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

    if file_node.is_folder {
        return Err(sqlx::Error::RowNotFound);
    }

    Ok(file_node)
}

pub async fn get_file_url(file_node: &FileNode<'_>) -> anyhow::Result<Option<Url>> {
    Ok(if file_node.is_file && !file_node.is_trashed().await? {
        let file_url = API_CONFIG.base_url.join(&format!("files/{}", file_node.id))?;

        Some(file_url)
    } else {
        None
    })
}

pub async fn get_file_thumbnail_url(file_node: &FileNode<'_>, width: u16, height: u16) -> anyhow::Result<Option<Url>> {
    Ok(
        if file_node.is_file
            && file_node
                .blob_file_type()
                .await?
                .is_some_and(|file_type| file_type.support_thumbnails())
        {
            let thumbnail_segment = if file_node.is_trashed().await? {
                "trashed"
            } else {
                "thumbnail"
            };

            let file_url = API_CONFIG.base_url.join(&format!(
                "files/{}/{thumbnail_segment}?width={width}&height={height}",
                file_node.id
            ))?;

            Some(file_url)
        } else {
            None
        },
    )
}

pub(crate) async fn get_folder_by_id<'a>(id: Uuid) -> sqlx::Result<FileNode<'a>> {
    let file_node = get_file_node_by_id(id).await?;

    if file_node.is_file {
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

    if file_node.is_file {
        return Err(sqlx::Error::RowNotFound);
    }

    Ok(file_node)
}
pub(crate) async fn suggest_file_node_name(user: &User<'_>, parent: Option<&FileNode<'_>>, value: &str) -> String {
    let mut name_index = 1;
    let value = value.trim();
    let mut name = value.to_owned();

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

    while file_node_name_exists(user, None, parent, &name).await {
        name = format!("{name_without_extension} ({name_index}){extension}");
        name_index += 1;
    }

    name
}

#[cfg(test)]
mod tests {
    use crate::commands::{insert_file, move_file_node_to_trash, update_file_node_name, update_file_node_parent};
    use crate::test_utils::*;

    use super::*;

    #[tokio::test(flavor = "multi_thread")]
    async fn get_file_nodes_search_with_empty_query_returns_empty() {
        let user = insert_test_user(None).await;

        let file_nodes = get_file_nodes_search(&user, "  ").await.unwrap();

        assert!(file_nodes.is_empty());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_file_nodes_search_sorts_by_folder_rank_then_name() {
        let user = insert_test_user(None).await;
        let folders = insert_test_folders(Some(&user), None, 3).await;
        let files = insert_test_files(Some(&user), 3).await;

        for (folder, name) in folders.iter().zip([
            "Omega folder nebula nebula",
            "Zulu folder nebula",
            "Alpha folder nebula",
        ]) {
            update_file_node_name(folder, name).await.unwrap();
        }

        for (file, name) in files.iter().zip([
            "Nova file nebula nebula nebula",
            "Zulu file nebula",
            "Alpha file nebula",
        ]) {
            update_file_node_name(file, name).await.unwrap();
        }

        let file_nodes = get_file_nodes_search(&user, "nebula").await.unwrap();
        let names: Vec<_> = file_nodes.iter().map(|file_node| file_node.name.as_ref()).collect();

        assert_eq!(
            names,
            [
                "Omega folder nebula nebula",
                "Alpha folder nebula",
                "Zulu folder nebula",
                "Nova file nebula nebula nebula",
                "Alpha file nebula",
                "Zulu file nebula",
            ]
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_file_nodes_search_excludes_matches_under_trashed_folders() {
        let folder = insert_test_folder(None, None).await;
        let user = folder.user().await.unwrap();

        update_file_node_name(&folder, "nebula parent").await.unwrap();

        let file = insert_test_file(Some(&user)).await;
        let file = update_file_node_name(&file, "nebula hidden child").await.unwrap();

        update_file_node_parent(&file, Some(&folder)).await.unwrap();

        assert_eq!(get_file_nodes_search(&user, "nebula").await.unwrap().len(), 2);

        move_file_node_to_trash(&folder).await.unwrap();

        assert!(get_file_nodes_search(&user, "nebula").await.unwrap().is_empty());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn delete_file_with_valid_params_returns_ok() {
        let file = insert_test_file(None).await;

        let result = delete_file_node(&file).await;

        assert!(result.is_ok());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn delete_folder_with_valid_params_returns_ok() {
        let folder = insert_test_folder(None, None).await;

        let result = delete_file_node(&folder).await;

        assert!(result.is_ok());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_file_nodes_with_valid_params_returns_ok() {
        let parent = insert_test_folder(None, None).await;
        let user = parent.user().await.unwrap();
        insert_test_folder(Some(&user), Some(&parent)).await;

        let result = get_file_nodes(&user, Some(&parent)).await;

        assert!(result.is_ok());

        let all_file_nodes = result.unwrap();

        assert_eq!(all_file_nodes.len(), 1);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_file_nodes_with_no_parent_returns_ok() {
        let folder = insert_test_folder(None, None).await;
        let user = folder.user().await.unwrap();

        let result = get_file_nodes(&user, None).await;

        assert!(result.is_ok());

        let all_file_nodes = result.unwrap();

        assert_eq!(all_file_nodes.len(), 1);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_file_by_id_with_valid_params_returns_ok() {
        let file = insert_test_file(None).await;
        let user = file.user().await.unwrap();

        let result = get_file_by_id(file.id).await;

        let returned_file = result.unwrap();

        assert_eq!(returned_file.id, file.id);
        assert_eq!(returned_file.user_id, user.id);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_file_by_id_with_folder_id_returns_err() {
        let folder = insert_test_folder(None, None).await;

        let result = get_file_by_id(folder.id).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_folder_by_user_and_id_with_valid_params_returns_ok() {
        let folder = insert_test_folder(None, None).await;
        let user = folder.user().await.unwrap();

        let result = get_folder_by_user_and_id(&user, folder.id, Some(&user)).await;

        let returned_folder = result.unwrap();

        assert_eq!(returned_folder.id, folder.id);
        assert_eq!(returned_folder.user_id, user.id);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_folder_by_user_and_id_with_invalid_user_returns_err() {
        let user = insert_test_user(None).await;
        let folder = insert_test_folder(None, None).await;

        let result = get_folder_by_user_and_id(&user, folder.id, Some(&user)).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn file_node_name_exists_without_file_node_finds_existing_name() {
        let parent = insert_test_folder(None, None).await;
        let user = parent.user().await.unwrap();
        let child = insert_test_folder(Some(&user), Some(&parent)).await;
        update_file_node_name(&child, "Photo").await.unwrap();

        assert!(file_node_name_exists(&user, None, Some(&parent), "photo").await);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn file_node_name_exists_with_file_node_excludes_itself() {
        let folder = insert_test_folder(None, None).await;
        let user = folder.user().await.unwrap();

        assert!(!file_node_name_exists(&user, Some(&folder), None, &folder.name).await);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn file_node_name_exists_ignores_trashed_file_node() {
        let parent = insert_test_folder(None, None).await;
        let user = parent.user().await.unwrap();
        let child = insert_test_folder(Some(&user), Some(&parent)).await;
        update_file_node_name(&child, "Photo").await.unwrap();

        assert!(file_node_name_exists(&user, None, Some(&parent), "Photo").await);

        move_file_node_to_trash(&child).await.unwrap();

        assert!(!file_node_name_exists(&user, None, Some(&parent), "Photo").await);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn suggest_file_node_name_without_conflict_returns_original_name() {
        let user = insert_test_user(None).await;

        let name = suggest_file_node_name(&user, None, "Photo.png").await;

        assert_eq!(name, "Photo.png");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn suggest_file_node_name_with_conflict_appends_index_before_extension() {
        let user = insert_test_user(None).await;
        let blob = insert_test_blob().await;

        insert_file(&user, None, &blob, "Photo.png").await.unwrap();

        assert_eq!(suggest_file_node_name(&user, None, "Photo.png").await, "Photo (1).png");

        insert_file(&user, None, &blob, "Photo (1).png").await.unwrap();

        assert_eq!(suggest_file_node_name(&user, None, "Photo.png").await, "Photo (2).png");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn suggest_file_node_name_with_conflict_trims_whitespace_before_splitting_extension() {
        let user = insert_test_user(None).await;
        let blob = insert_test_blob().await;

        insert_file(&user, None, &blob, "Photo.png").await.unwrap();

        let name = suggest_file_node_name(&user, None, "  Photo.png  ").await;

        assert_eq!(name, "Photo (1).png");
    }
}
