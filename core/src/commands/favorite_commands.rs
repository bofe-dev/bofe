use crate::models::{Favorite, FileNode, User};

pub async fn insert_favorite(user: &User<'_>, file_node: &FileNode<'_>) -> sqlx::Result<Favorite> {
    let db_pool = crate::db_pool().await;

    let favorite = sqlx::query_as!(
        Favorite,
        r#"INSERT INTO favorites (user_id, file_node_id) VALUES ($1, $2)
        RETURNING
            id,
            user_id,
            file_node_id,
            created_at"#,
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
