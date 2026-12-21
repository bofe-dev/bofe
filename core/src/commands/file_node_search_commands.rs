use crate::enums::FileNodeVisibility;
use crate::models::{FileNode, User};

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
            label_ids,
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
            ) AND user_id = $1 AND (
                search @@ websearch_to_tsquery('english', $2)
                OR name ilike '%'||$2||'%'
                OR EXISTS (
                    SELECT 1 FROM labels
                    WHERE labels.user_id = $1
                        AND labels.id = ANY(f0.label_ids)
                        AND (
                            labels.search @@ websearch_to_tsquery('english', $2)
                            OR labels.name ilike '%'||$2||'%'
                        )
                )
            )
        ORDER BY is_folder DESC, ts_rank(search, websearch_to_tsquery('english', $2)) DESC, name ASC"#,
        user.id, // $1
        query,   // $2
    )
    .fetch_all(db_pool)
    .await
}

#[cfg(test)]
mod tests {
    use crate::commands::{move_file_node_to_trash, update_file_node, update_file_node_name, update_file_node_parent};
    use crate::params::UpdateFileNodeParams;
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
    async fn get_file_nodes_search_matches_label_names() {
        let user = insert_test_user(None).await;
        let label = insert_test_label(Some(&user)).await;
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

        let file_nodes = get_file_nodes_search(&user, &label.name).await.unwrap();

        assert_eq!(file_nodes.len(), 1);
        assert_eq!(file_nodes[0].id, folder.id);
    }
}
