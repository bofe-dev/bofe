use async_graphql::Data;
use async_graphql::http::ALL_WEBSOCKET_PROTOCOLS;
use async_graphql_axum::{GraphQLBatchRequest, GraphQLProtocol, GraphQLResponse, GraphQLWebSocket};
use axum::extract::{State, WebSocketUpgrade};
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Result};
use axum_client_ip::ClientIp;
use bofe_core::models::{Application, Session};
use serde::Deserialize;

use bofe_core::commands;
use bofe_core::graphql::GraphqlSchema;

use crate::helpers::{HeaderMapExt, OrHttpError, Resources};

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct WsInitialPayload {
    app_token: String,
    session_token: Option<String>,
}

#[allow(clippy::result_large_err)]
#[tracing::instrument(skip_all)]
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

                let application = commands::get_application_by_token(&payload.app_token).await?;

                data.insert(application.clone());

                if let Some(session_token) = payload.session_token {
                    let session = commands::get_session_by_token(&session_token).await?;
                    let user = session.user().await?;

                    data.insert(session);
                    data.insert(user);
                }

                Ok(data)
            })
            .serve()
    }))
}

#[allow(clippy::result_large_err)]
#[tracing::instrument(skip_all)]
pub async fn post_graphql(
    req_headers: HeaderMap,
    ClientIp(client_ip): ClientIp,
    Resources((application, session_opt)): Resources<(Application<'static>, Option<Session<'static>>)>,
    State(schema): State<GraphqlSchema>,
    batch_request: GraphQLBatchRequest,
) -> Result<GraphQLResponse> {
    let l10n = req_headers.l10n();

    let mut batch_request = batch_request
        .into_inner()
        .data(application.clone())
        .data(client_ip)
        .data(l10n);

    if let Some(session) = session_opt {
        let user = session.user().await.or_internal_server_error()?;

        batch_request = batch_request.data(session).data(user);
    }

    Ok(schema.execute_batch(batch_request).await.into())
}
