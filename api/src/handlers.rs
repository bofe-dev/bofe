use async_graphql::http::ALL_WEBSOCKET_PROTOCOLS;
use async_graphql_axum::{GraphQLBatchRequest, GraphQLProtocol, GraphQLResponse, GraphQLWebSocket};
use axum::Json;
use axum::extract::{State, WebSocketUpgrade};
use axum::http::HeaderMap;
use axum::http::header::ACCEPT_LANGUAGE;
use axum::response::{IntoResponse, Result};
use axum_client_ip::ClientIp;

use bofe_core::Info;
use bofe_core::graphql::GraphqlSchema;
use bofe_core::locales::L10n;

#[allow(clippy::result_large_err)]
pub async fn get_graphql_ws(
    State(schema): State<GraphqlSchema>,
    protocol: GraphQLProtocol,
    websocket: WebSocketUpgrade,
) -> Result<impl IntoResponse> {
    Ok(websocket
        .protocols(ALL_WEBSOCKET_PROTOCOLS)
        .on_upgrade(move |stream| GraphQLWebSocket::new(stream, schema.clone(), protocol).serve()))
}

pub async fn get_index() -> impl IntoResponse {
    Json(Info::default())
}

#[allow(clippy::result_large_err)]
pub async fn post_graphql(
    headers: HeaderMap,
    State(schema): State<GraphqlSchema>,
    ClientIp(client_ip): ClientIp,
    batch_request: GraphQLBatchRequest,
) -> Result<GraphQLResponse> {
    let l10n = headers
        .get(ACCEPT_LANGUAGE)
        .and_then(|value| value.to_str().ok())
        .and_then(|langs| langs.split(',').next())
        .map(|lang| L10n::from(lang.trim()))
        .unwrap_or_default();

    let batch_request = batch_request.into_inner().data(client_ip).data(l10n);

    Ok(schema.execute_batch(batch_request).await.into())
}
