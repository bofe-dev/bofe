use std::net::IpAddr;

use cached::AsyncRedisCache;
use cached::macros::concurrent_cached;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::config::FILE_CONFIG;
use crate::constants::CACHE_PREFIX_GET_FILE_SESSION_BY_TOKEN;
use crate::models::{FileApplication, FileNode, FileSession, Session};

use super::{random_string, redis_cache_store};

fn generate_file_session_token(file_node_id: Uuid) -> String {
    format!("{file_node_id}:{}", random_string(FILE_CONFIG.session_token_length()))
}

#[concurrent_cached(
    map_error = r##"|_| sqlx::Error::RowNotFound"##,
    convert = r#"{ token.to_owned() }"#,
    ty = "AsyncRedisCache<String, FileSession>",
    create = r##"{ redis_cache_store(CACHE_PREFIX_GET_FILE_SESSION_BY_TOKEN).await }"##
)]
pub async fn get_file_session_by_token<'a>(token: &str) -> sqlx::Result<FileSession<'a>> {
    if token.is_empty() {
        return Err(sqlx::Error::RowNotFound);
    }

    let db_pool = crate::db_pool().await;

    sqlx::query_as!(
        FileSession,
        "SELECT * FROM file_sessions WHERE token = $1 AND expires_at > current_timestamp LIMIT 1",
        token // $1
    )
    .fetch_one(db_pool)
    .await
}

pub(crate) async fn insert_file_session<'a>(
    file_application: &FileApplication<'_>,
    session: &Session<'_>,
    file_node: &FileNode<'_>,
    ip_address: &IpAddr,
) -> sqlx::Result<FileSession<'a>> {
    let user = session.user().await?;

    if file_node.is_folder || !file_node.is_visible_to(Some(&user)) {
        return Err(sqlx::Error::InvalidArgument("file_node".to_owned()));
    }

    let db_pool = crate::db_pool().await;

    let token = generate_file_session_token(file_node.id);
    let expires_at = OffsetDateTime::now_utc() + FILE_CONFIG.session_ttl();

    sqlx::query_as!(
        FileSession,
        "INSERT INTO file_sessions (file_application_id, session_id, file_node_id, token, ip_address, expires_at)
        VALUES ($1, $2, $3, $4, $5, $6) RETURNING *",
        file_application.id,    // $1
        session.id,             // $2
        file_node.id,           // $3
        token,                  // $4
        ip_address.to_string(), // $5
        expires_at,             // $6
    )
    .fetch_one(db_pool)
    .await
}

#[cfg(test)]
mod tests {
    use crate::test_utils::{
        fake_ip_addr, insert_test_file, insert_test_file_application, insert_test_folder, insert_test_session,
    };

    use super::*;

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_file_session_with_valid_params_returns_ok() {
        let file_application = insert_test_file_application().await;
        let session = insert_test_session().await;
        let user = session.user().await.unwrap();
        let file_node = insert_test_file(Some(&user)).await;
        let ip_address = fake_ip_addr();

        let result = insert_file_session(&file_application, &session, &file_node, &ip_address).await;

        assert!(result.is_ok());

        let file_session = result.unwrap();

        assert_eq!(file_session.file_application_id, file_application.id);
        assert_eq!(file_session.session_id, session.id);
        assert_eq!(file_session.file_node_id, file_node.id);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_file_session_with_folder_returns_err() {
        let file_application = insert_test_file_application().await;
        let session = insert_test_session().await;
        let user = session.user().await.unwrap();
        let file_node = insert_test_folder(Some(&user), None).await;
        let ip_address = fake_ip_addr();

        let result = insert_file_session(&file_application, &session, &file_node, &ip_address).await;

        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert_file_session_with_invalid_user_returns_err() {
        let file_application = insert_test_file_application().await;
        let session = insert_test_session().await;
        let file_node = insert_test_file(None).await;
        let ip_address = fake_ip_addr();

        let result = insert_file_session(&file_application, &session, &file_node, &ip_address).await;

        assert!(result.is_err());
    }
}
