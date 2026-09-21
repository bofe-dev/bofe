use async_graphql::Data;
use async_graphql::http::ALL_WEBSOCKET_PROTOCOLS;
use async_graphql_axum::{GraphQLBatchRequest, GraphQLProtocol, GraphQLResponse, GraphQLWebSocket};
use axum::Json;
use axum::body::Body;
use axum::extract::{Path, Query, State, WebSocketUpgrade};
use axum::http::HeaderMap;
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE};
use axum::response::{IntoResponse, Result};
use axum_client_ip::ClientIp;
use serde::Deserialize;

use bofe_core::graphql::GraphqlSchema;
use bofe_core::{Info, commands};
use uuid::Uuid;

use crate::constants::RESPONSE_ERROR_BAD_REQUEST;
use crate::helpers::{AuthenticationExt, AuthorizationBearer, HeaderMapExt, OrHttpError};

#[derive(Deserialize)]
pub struct FileQuery {
    token: String,
    download: Option<bool>,
}

#[derive(Deserialize)]
pub struct ThumbnailQuery {
    token: String,
    width: Option<u16>,
    height: Option<u16>,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct WsInitialPayload {
    app_token: String,
    session_token: Option<String>,
}

#[allow(clippy::result_large_err)]
pub async fn get_file(Path(id): Path<Uuid>, Query(params): Query<FileQuery>) -> Result<impl IntoResponse> {
    let file_node = commands::get_file_by_id(id).await.or_not_found()?;
    let _ = commands::get_file_access_by_token(&params.token)
        .await
        .or_forbidden()?
        .with_file_node(&file_node)
        .or_forbidden()?;

    let blob = file_node
        .blob()
        .await
        .or_internal_server_error()?
        .or_internal_server_error()?;
    let content = blob.read().or_internal_server_error()?;
    let content_len = content.len();
    let body = Body::from(content);

    let resp_headers = [
        (CONTENT_TYPE, blob.file_type.to_string()),
        (CONTENT_LENGTH, content_len.to_string()),
        (
            CONTENT_DISPOSITION,
            format!(
                "{}; filename=\"{}\"",
                if params.download == Some(true) {
                    "attachment"
                } else {
                    "inline"
                },
                file_node.name
            ),
        ),
    ];

    Ok((resp_headers, body))
}

#[allow(clippy::result_large_err)]
pub async fn get_file_thumbnail(
    Path(id): Path<Uuid>,
    Query(params): Query<ThumbnailQuery>,
) -> Result<impl IntoResponse> {
    let file_node = commands::get_file_by_id(id).await.or_not_found()?;
    let _ = commands::get_file_access_by_token(&params.token)
        .await
        .or_forbidden()?
        .with_file_node(&file_node)
        .or_forbidden()?;

    let blob = file_node
        .blob()
        .await
        .or_internal_server_error()?
        .or_internal_server_error()?;
    let file_type = blob.thumbnail_file_type();

    if !file_type.support_thumbnails() {
        return Err(RESPONSE_ERROR_BAD_REQUEST.clone().into());
    }

    let (width, height) = if let Some(width) = params.width
        && let Some(height) = params.height
    {
        (width, height)
    } else {
        (256, 256)
    };

    let content = blob.read_thumbnail(width, height).or_internal_server_error()?;
    let content_len = content.len();
    let body = Body::from(content);

    let res_headers = [
        (CONTENT_TYPE, file_type.to_string()),
        (CONTENT_LENGTH, content_len.to_string()),
        (
            CONTENT_DISPOSITION,
            format!(
                "inline; filename=\"{}_{}x{}.{}\"",
                file_node.name_without_extension(),
                width,
                height,
                file_type.extension()
            ),
        ),
    ];

    Ok((res_headers, body))
}

#[allow(clippy::result_large_err)]
pub async fn get_graphql_ws(
    State(schema): State<GraphqlSchema>,
    protocol: GraphQLProtocol,
    websocket: WebSocketUpgrade,
) -> Result<impl IntoResponse> {
    Ok(websocket.protocols(ALL_WEBSOCKET_PROTOCOLS).on_upgrade(move |stream| {
        GraphQLWebSocket::new(stream, schema.clone(), protocol)
            .on_connection_init(move |value: serde_json::Value| async move {
                let Ok(payload) = serde_json::from_value::<WsInitialPayload>(value) else {
                    return Err("Could not parse initial payload".into());
                };

                let mut data = Data::default();

                let application = commands::get_application_by_full_token(&payload.app_token).await?;

                if !application.has_all_scopes() {
                    return Err("Application does not have required scopes".into());
                }

                data.insert(application.clone());

                if let Some(session_token) = payload.session_token {
                    let session = commands::get_session_by_full_token(&session_token).await?;
                    let user = session.user().await?;

                    data.insert(session);
                    data.insert(user);
                }

                Ok(data)
            })
            .serve()
    }))
}

pub async fn get_index() -> impl IntoResponse {
    Json(Info::default())
}

#[allow(clippy::result_large_err)]
pub async fn post_graphql(
    req_headers: HeaderMap,
    ClientIp(client_ip): ClientIp,
    authorization: Option<AuthorizationBearer>,
    State(schema): State<GraphqlSchema>,
    batch_request: GraphQLBatchRequest,
) -> Result<GraphQLResponse> {
    let application = req_headers.application().await?;
    let l10n = req_headers.l10n();

    let mut batch_request = batch_request
        .into_inner()
        .data(application.clone())
        .data(client_ip)
        .data(l10n);

    if application.has_all_scopes()
        && let Some(session) = authorization.session_opt().await?
    {
        let user = session.user().await.or_internal_server_error()?;

        batch_request = batch_request.data(session).data(user);
    }

    if application.has_files_scopes()
        && let Some(file_access) = req_headers.file_access_opt().await?
    {
        batch_request = batch_request.data(file_access);
    }

    Ok(schema.execute_batch(batch_request).await.into())
}
