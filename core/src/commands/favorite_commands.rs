use crate::models::{Favorite, FileNode, User};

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

pub async fn get_favorites(user: &User<'_>) -> sqlx::Result<Vec<Favorite>> {
    let db_pool = crate::db_pool().await;

    sqlx::query_as!(
        Favorite,
        "SELECT f.*  FROM favorites AS f INNER JOIN file_nodes AS fn ON fn.id = f.file_node_id WHERE f.user_id = $1
        ORDER BY fn.is_folder DESC, fn.name ASC",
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
    use crate::test_utils::*;

    use super::*;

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
