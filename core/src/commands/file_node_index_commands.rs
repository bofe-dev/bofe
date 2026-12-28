use cached::{AsyncRedisCache, concurrent_cached};
use uuid::Uuid;

use crate::constants::CACHE_PREFIX_GET_FILE_NODES;
use crate::enums::FileNodeVisibility;
use crate::models::{FileNode, User};
use crate::pagination::{Page, PageParams};

use super::{get_file_node_by_id, redis_cache_store};

pub(crate) fn cache_key_get_file_nodes(user_id: Uuid, parent_id: Option<Uuid>) -> String {
    format!("{}:{}", user_id, parent_id.map(|id| id.to_string()).unwrap_or_default(),)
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
            label_ids,
            visibility AS "visibility!: FileNodeVisibility",
            is_file,
            is_folder,
            trashed_at,
            created_at,
            updated_at
        FROM file_nodes
        WHERE trashed_at IS NULL AND user_id = $1 AND parent_id IS NOT DISTINCT FROM $2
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

pub(crate) async fn paginate_file_nodes<'a>(
    page_params: PageParams,
    user: &User<'_>,
    parent: Option<&FileNode<'_>>,
) -> sqlx::Result<Page<FileNode<'a>>> {
    if parent.is_some() && parent.map(|p| p.user_id) != Some(user.id) {
        return Err(sqlx::Error::InvalidArgument("parent".to_owned()));
    }

    Page::new(
        &page_params,
        |node: &FileNode| node.id,
        async |after| get_file_node_by_id(after).await?.with_user(user)?.with_parent(parent),
        async |cursor_resource, limit| {
            let parent_id = parent.map(|p| p.id);
            let (cursor_id, cursor_name, cursor_is_file) = cursor_resource
                .map(|c| (Some(c.id), Some(c.name.to_string()), Some(c.is_file)))
                .unwrap_or_default();

            let db_pool = crate::db_pool().await;

            sqlx::query_as!(
                FileNode,
                r#"SELECT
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
                    updated_at
                FROM file_nodes
                WHERE
                    ($1::uuid IS NULL OR $2::citext IS NULL OR $3::bool IS NULL OR (is_file, name, id) > ($3, $2, $1))
                    AND trashed_at IS NULL AND user_id = $4 AND parent_id IS NOT DISTINCT FROM $5
                ORDER BY is_file ASC, name ASC LIMIT $6"#,
                cursor_id,      // $1
                cursor_name,    // $2
                cursor_is_file, // $3
                user.id,        // $4
                parent_id,      // $5
                limit           // $6
            )
            .fetch_all(db_pool)
            .await
        },
    )
    .await
}

pub(crate) async fn paginate_file_nodes_for_target_user<'a>(
    page_params: PageParams,
    user: &User<'_>,
    parent: Option<&FileNode<'_>>,
    target_user: Option<&User<'_>>,
    skip_private: bool,
) -> sqlx::Result<Page<FileNode<'a>>> {
    if parent.is_some() && parent.map(|p| p.user_id) != Some(user.id) {
        return Err(sqlx::Error::InvalidArgument("parent".to_owned()));
    }

    Page::new(
        &page_params,
        |node: &FileNode| node.id,
        async |after| {
            get_file_node_by_id(after)
                .await?
                .with_user(user)?
                .with_parent(parent)?
                .with_visibility_to(target_user)
        },
        async |cursor_resource, limit| {
            let (cursor_id, cursor_name, cursor_is_file) = cursor_resource
                .map(|c| (Some(c.id), Some(c.name.to_string()), Some(c.is_file)))
                .unwrap_or_default();
            let parent_id = parent.map(|p| p.id);
            let target_user_id = target_user.map(|u| u.id);

            let db_pool = crate::db_pool().await;

            sqlx::query_as!(
                FileNode,
                r#"SELECT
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
                    updated_at
                FROM file_nodes
                WHERE
                    ($1::uuid IS NULL OR $2::citext IS NULL OR $3::bool IS NULL OR (is_file, name, id) > ($3, $2, $1))
                    AND trashed_at IS NULL AND user_id = $4 AND parent_id IS NOT DISTINCT FROM $5
                    AND CASE visibility WHEN 'public' THEN TRUE WHEN 'users' THEN $6::uuid IS NOT NULL
                        ELSE user_id IS NOT DISTINCT FROM $6 AND $7 IS FALSE END
                ORDER BY is_file ASC, name ASC LIMIT $8"#,
                cursor_id,      // $1
                cursor_name,    // $2
                cursor_is_file, // $3
                user.id,        // $4
                parent_id,      // $5
                target_user_id, // $6
                skip_private,   // $7
                limit           // $8
            )
            .fetch_all(db_pool)
            .await
        },
    )
    .await
}

#[cfg(test)]
mod tests {
    use crate::commands::{insert_folder, update_file_node_name};
    use crate::enums::FileNodeVisibility;
    use crate::params::FolderParams;
    use crate::test_utils::*;

    use super::*;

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
    async fn paginate_file_nodes_orders_folders_before_files_and_paginates() {
        let user = insert_test_user(None).await;
        let folder_b = insert_test_folder(Some(&user), None).await;
        update_file_node_name(&folder_b, "B folder nebula").await.unwrap();
        let folder_a = insert_test_folder(Some(&user), None).await;
        update_file_node_name(&folder_a, "A folder nebula").await.unwrap();
        let file_b = insert_test_file(Some(&user)).await;
        update_file_node_name(&file_b, "B file nebula").await.unwrap();
        let file_a = insert_test_file(Some(&user)).await;
        update_file_node_name(&file_a, "A file nebula").await.unwrap();

        let first_page = paginate_file_nodes(PageParams::new(None, Some(2)), &user, None)
            .await
            .unwrap();
        let first_names: Vec<_> = first_page.nodes.iter().map(|node| node.name.as_ref()).collect();
        assert_eq!(first_names, ["A folder nebula", "B folder nebula"]);
        assert!(first_page.has_next_page);
        assert_eq!(first_page.end_cursor, Some(folder_b.id));

        let second_page = paginate_file_nodes(PageParams::new(first_page.end_cursor, Some(2)), &user, None)
            .await
            .unwrap();
        let second_names: Vec<_> = second_page.nodes.iter().map(|node| node.name.as_ref()).collect();
        assert_eq!(second_names, ["A file nebula", "B file nebula"]);
        assert!(!second_page.has_next_page);
        assert_eq!(second_page.end_cursor, Some(file_b.id));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn paginate_file_nodes_with_parent_from_another_user_returns_error() {
        let parent = insert_test_folder(None, None).await;
        let other_user = insert_test_user(None).await;

        let result = paginate_file_nodes(PageParams::default(), &other_user, Some(&parent)).await;

        assert!(matches!(
            result,
            Err(sqlx::Error::InvalidArgument(name)) if name == "parent"
        ));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn paginate_file_nodes_for_target_user_filters_invisible_and_private_nodes() {
        let owner = insert_test_user(None).await;
        let viewer = insert_test_user(None).await;

        let public_folder = insert_folder(
            &owner,
            FolderParams {
                parent_id: None,
                name: fake_name(),
                visibility: FileNodeVisibility::Public,
                label_ids: vec![],
            },
        )
        .await
        .unwrap();
        let users_folder = insert_folder(
            &owner,
            FolderParams {
                parent_id: None,
                name: fake_name(),
                visibility: FileNodeVisibility::Users,
                label_ids: vec![],
            },
        )
        .await
        .unwrap();
        let private_folder = insert_folder(
            &owner,
            FolderParams {
                parent_id: None,
                name: fake_name(),
                visibility: FileNodeVisibility::Private,
                label_ids: vec![],
            },
        )
        .await
        .unwrap();

        let anonymous_page = paginate_file_nodes_for_target_user(PageParams::default(), &owner, None, None, false)
            .await
            .unwrap();
        assert_eq!(anonymous_page.nodes.len(), 1);
        assert_eq!(anonymous_page.nodes[0].id, public_folder.id);

        let viewer_page =
            paginate_file_nodes_for_target_user(PageParams::default(), &owner, None, Some(&viewer), false)
                .await
                .unwrap();
        let viewer_ids: Vec<_> = viewer_page.nodes.iter().map(|node| node.id).collect();
        assert_eq!(viewer_ids.len(), 2);
        assert!(viewer_ids.contains(&public_folder.id));
        assert!(viewer_ids.contains(&users_folder.id));
        assert!(!viewer_ids.contains(&private_folder.id));

        let owner_page = paginate_file_nodes_for_target_user(PageParams::default(), &owner, None, Some(&owner), false)
            .await
            .unwrap();
        assert_eq!(owner_page.nodes.len(), 3);

        let owner_skip_private_page =
            paginate_file_nodes_for_target_user(PageParams::default(), &owner, None, Some(&owner), true)
                .await
                .unwrap();
        let skip_private_ids: Vec<_> = owner_skip_private_page.nodes.iter().map(|node| node.id).collect();
        assert_eq!(skip_private_ids.len(), 2);
        assert!(!skip_private_ids.contains(&private_folder.id));
    }
}
