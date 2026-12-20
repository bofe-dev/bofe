use uuid::Uuid;

use crate::models::{Favorite, FileNode, User};

pub async fn delete_favorite(favorite: &Favorite) -> sqlx::Result<bool> {
    let db_pool = crate::db_pool().await;

    sqlx::query!(
        "DELETE FROM favorites WHERE id = $1",
        favorite.id // $1
    )
    .execute(db_pool)
    .await?;

    Ok(true)
}

pub async fn file_node_is_favorite(file_node: &FileNode<'_>, user: &User<'_>) -> sqlx::Result<bool> {
    let db_pool = crate::db_pool().await;

    sqlx::query_scalar!(
        r#"SELECT EXISTS(SELECT 1 FROM favorites WHERE user_id = $1 AND file_node_id = $2) AS "exists!""#,
        user.id,      // $1
        file_node.id, // $2
    )
    .fetch_one(db_pool)
    .await
}

pub async fn get_favorite_by_user_and_file_node(user: &User<'_>, file_node_id: Uuid) -> sqlx::Result<Favorite> {
    let db_pool = crate::db_pool().await;

    sqlx::query_as!(
        Favorite,
        r#"SELECT f.*
        FROM favorites AS f
        INNER JOIN file_nodes AS fn ON fn.id = f.file_node_id
        WHERE
            f.file_node_id = $1 AND f.user_id = $2
            AND (fn.visibility != 'private' OR fn.user_id = $2)
            AND fn.trashed_at IS NULL
            AND (fn.parent_id IS NULL OR
                (WITH RECURSIVE parents AS (
                    SELECT id, parent_id, trashed_at FROM file_nodes WHERE id = fn.parent_id AND is_folder
                    UNION ALL
                    SELECT f1.id, f1.parent_id, f1.trashed_at FROM file_nodes AS f1, parents AS p
                    WHERE f1.id = p.parent_id AND f1.is_folder
                ) SELECT id FROM parents WHERE trashed_at IS NOT NULL LIMIT 1) IS NULL)
        LIMIT 1"#,
        file_node_id, // $1
        user.id,      // $2
    )
    .fetch_one(db_pool)
    .await
}

pub async fn get_favorites(user: &User<'_>) -> sqlx::Result<Vec<Favorite>> {
    let db_pool = crate::db_pool().await;

    sqlx::query_as!(
        Favorite,
        r#"SELECT f.*
        FROM favorites AS f
        INNER JOIN file_nodes AS fn ON fn.id = f.file_node_id
        WHERE
            f.user_id = $1
            AND (fn.visibility != 'private' OR fn.user_id = $1)
            AND fn.trashed_at IS NULL
            AND (fn.parent_id IS NULL OR
                (WITH RECURSIVE parents AS (
                    SELECT id, parent_id, trashed_at FROM file_nodes WHERE id = fn.parent_id AND is_folder
                    UNION ALL
                    SELECT f1.id, f1.parent_id, f1.trashed_at FROM file_nodes AS f1, parents AS p
                    WHERE f1.id = p.parent_id AND f1.is_folder
                ) SELECT id FROM parents WHERE trashed_at IS NOT NULL LIMIT 1) IS NULL)
        ORDER BY fn.is_folder DESC, fn.name ASC"#,
        user.id, // $1
    )
    .fetch_all(db_pool)
    .await
}

pub async fn insert_favorite(user: &User<'_>, file_node: &FileNode<'_>) -> sqlx::Result<Favorite> {
    let db_pool = crate::db_pool().await;

    let favorite = sqlx::query_as!(
        Favorite,
        "INSERT INTO favorites (user_id, file_node_id) VALUES ($1, $2) RETURNING *",
        user.id,      // $1
        file_node.id, // $2
    )
    .fetch_one(db_pool)
    .await?;

    Ok(favorite)
}

#[cfg(test)]
mod tests {
    use crate::commands;
    use crate::enums::FileNodeVisibility;
    use crate::test_utils::*;

    use super::*;

    #[tokio::test(flavor = "multi_thread")]
    async fn delete_favorite_with_valid_favorite_returns_true() {
        let user = insert_test_user(None).await;
        let favorite = insert_test_favorite(Some(&user)).await;
        let file_node = commands::get_file_node_by_id(favorite.file_node_id).await.unwrap();

        let result = delete_favorite(&favorite).await;

        assert!(result.is_ok());
        assert!(result.unwrap());
        assert!(!file_node_is_favorite(&file_node, &user).await.unwrap());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_favorite_by_user_and_file_node_with_valid_params_returns_ok() {
        let user = insert_test_user(None).await;
        let favorite = insert_test_favorite(Some(&user)).await;

        let result = get_favorite_by_user_and_file_node(&user, favorite.file_node_id).await;

        assert!(result.is_ok());

        let result = result.unwrap();

        assert_eq!(result.id, favorite.id);
        assert_eq!(result.user_id, user.id);
        assert_eq!(result.file_node_id, favorite.file_node_id);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_favorite_by_user_and_file_node_without_favorite_returns_err() {
        let user = insert_test_user(None).await;
        let file_node = insert_test_file(Some(&user)).await;

        let result = get_favorite_by_user_and_file_node(&user, file_node.id).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_favorite_by_user_and_file_node_with_other_user_favorite_returns_err() {
        let user = insert_test_user(None).await;
        let other_user = insert_test_user(None).await;
        let favorite = insert_test_favorite(Some(&other_user)).await;

        let result = get_favorite_by_user_and_file_node(&user, favorite.file_node_id).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_favorite_by_user_and_file_node_with_trashed_file_node_returns_err() {
        let user = insert_test_user(None).await;
        let file_node = insert_test_file(Some(&user)).await;

        insert_favorite(&user, &file_node).await.unwrap();
        commands::move_file_node_to_trash(&file_node).await.unwrap();

        let result = get_favorite_by_user_and_file_node(&user, file_node.id).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_favorite_by_user_and_file_node_with_private_file_node_from_other_user_returns_err() {
        let user = insert_test_user(None).await;
        let other_user = insert_test_user(None).await;
        let file_node = insert_test_file(Some(&other_user)).await;

        insert_favorite(&user, &file_node).await.unwrap();

        let result = get_favorite_by_user_and_file_node(&user, file_node.id).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn file_node_is_favorite_without_favorite_returns_false() {
        let user = insert_test_user(None).await;
        let file_node = insert_test_file(Some(&user)).await;

        let result = file_node_is_favorite(&file_node, &user).await;

        assert!(result.is_ok());
        assert!(!result.unwrap());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn file_node_is_favorite_with_favorite_returns_true() {
        let user = insert_test_user(None).await;
        let favorite = insert_test_favorite(Some(&user)).await;
        let file_node = commands::get_file_node_by_id(favorite.file_node_id).await.unwrap();

        let result = file_node_is_favorite(&file_node, &user).await;

        assert!(result.is_ok());
        assert!(result.unwrap());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_favorites_excludes_trashed_file_node() {
        let user = insert_test_user(None).await;
        let file_node = insert_test_file(Some(&user)).await;

        insert_favorite(&user, &file_node).await.unwrap();
        commands::move_file_node_to_trash(&file_node).await.unwrap();

        let result = get_favorites(&user).await.unwrap();

        assert!(result.is_empty());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_favorites_includes_public_and_excludes_private_file_nodes_from_other_user() {
        let user = insert_test_user(None).await;
        let other_user = insert_test_user(None).await;
        let private_file_node = insert_test_file(Some(&other_user)).await;
        let public_file_node = insert_test_file(Some(&other_user)).await;

        commands::update_file_node_visibility(&public_file_node, FileNodeVisibility::Public)
            .await
            .unwrap();

        insert_favorite(&user, &private_file_node).await.unwrap();

        let public_favorite = insert_favorite(&user, &public_file_node).await.unwrap();

        let result = get_favorites(&user).await.unwrap();

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].id, public_favorite.id);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_favorites_without_favorites_returns_empty() {
        let user = insert_test_user(None).await;

        let result = get_favorites(&user).await;

        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_favorites_with_multiple_favorites_returns_all_user_favorites() {
        let user = insert_test_user(None).await;
        let favorites = insert_test_favorites(Some(&user), 2).await;

        let result = get_favorites(&user).await.unwrap();

        assert_eq!(result.len(), 2);

        let favorite_ids: Vec<uuid::Uuid> = favorites.iter().map(|favorite| favorite.id).collect();
        let result_ids: Vec<uuid::Uuid> = result.iter().map(|favorite| favorite.id).collect();

        for favorite_id in favorite_ids {
            assert!(result_ids.contains(&favorite_id));
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_favorites_with_favorites_returns_only_user_favorites() {
        let user = insert_test_user(None).await;
        let other_user = insert_test_user(None).await;
        let favorite = insert_test_favorite(Some(&user)).await;

        insert_test_favorite(Some(&other_user)).await;

        let result = get_favorites(&user).await;

        assert!(result.is_ok());

        let favorites = result.unwrap();

        assert_eq!(favorites.len(), 1);
        assert_eq!(favorites[0].id, favorite.id);
        assert_eq!(favorites[0].user_id, user.id);
        assert_eq!(favorites[0].file_node_id, favorite.file_node_id);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn get_favorites_orders_folders_first_then_by_name() {
        let user = insert_test_user(None).await;
        let blob = insert_test_blob().await;
        let file_a = commands::insert_file(&user, None, &blob, "a.txt").await.unwrap();
        let file_b = commands::insert_file(&user, None, &blob, "b.txt").await.unwrap();
        let folder = insert_test_folder(Some(&user), None).await;

        insert_favorite(&user, &file_b).await.unwrap();
        insert_favorite(&user, &folder).await.unwrap();
        insert_favorite(&user, &file_a).await.unwrap();

        let favorites = get_favorites(&user).await.unwrap();

        assert_eq!(favorites.len(), 3);
        assert_eq!(favorites[0].file_node_id, folder.id);
        assert_eq!(favorites[1].file_node_id, file_a.id);
        assert_eq!(favorites[2].file_node_id, file_b.id);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_favorite_with_valid_file_node_returns_ok() {
        let user = insert_test_user(None).await;
        let file_node = insert_test_file(Some(&user)).await;

        let result = insert_favorite(&user, &file_node).await;

        assert!(result.is_ok());

        let favorite = result.unwrap();

        assert_eq!(favorite.user_id, user.id);
        assert_eq!(favorite.file_node_id, file_node.id);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_favorite_with_same_file_node_twice_returns_err() {
        let user = insert_test_user(None).await;
        let file_node = insert_test_file(Some(&user)).await;

        insert_favorite(&user, &file_node).await.unwrap();

        let result = insert_favorite(&user, &file_node).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_favorite_with_private_file_node_from_other_user_returns_err() {
        let user = insert_test_user(None).await;
        let file_node = insert_test_file(None).await;

        let result = commands::get_file_node_by_id(file_node.id)
            .await
            .unwrap()
            .with_visibility_to(Some(&user));

        assert!(result.is_err());
    }
}
