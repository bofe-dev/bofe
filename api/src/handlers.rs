use async_graphql::Data;
use async_graphql::http::ALL_WEBSOCKET_PROTOCOLS;
use async_graphql_axum::{GraphQLBatchRequest, GraphQLProtocol, GraphQLResponse, GraphQLWebSocket};
use axum::Json;
use axum::extract::{State, WebSocketUpgrade};
use axum::http::HeaderMap;
use axum::http::header::ACCEPT_LANGUAGE;
use axum::response::{IntoResponse, Result};
use axum_client_ip::ClientIp;
use axum_extra::TypedHeader;
use axum_extra::headers::Authorization;
use axum_extra::headers::authorization::Bearer;
use serde::Deserialize;

use bofe_core::graphql::GraphqlSchema;
use bofe_core::locales::L10n;
use bofe_core::{Info, commands};

use crate::constants::*;

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct WsInitialPayload {
    app_token: String,
    session_token: Option<String>,
}

trait OrHttpError<T> {
    #[allow(clippy::result_large_err)]
    fn or_forbidden(self) -> Result<T>;

    #[allow(clippy::result_large_err)]
    fn or_internal_server_error(self) -> Result<T>;

    #[allow(clippy::result_large_err)]
    fn or_unauthorized(self) -> Result<T>;
}

impl<T> OrHttpError<T> for Option<T> {
    fn or_forbidden(self) -> Result<T> {
        self.ok_or_else(|| RESPONSE_ERROR_FORBIDDEN.clone().into())
    }

    fn or_internal_server_error(self) -> Result<T> {
        self.ok_or_else(|| RESPONSE_ERROR_INTERNAL_SERVER_ERROR.clone().into())
    }

    fn or_unauthorized(self) -> Result<T> {
        self.ok_or_else(|| RESPONSE_ERROR_UNAUTHORIZED.clone().into())
    }
}

impl<T, E> OrHttpError<T> for Result<T, E> {
    fn or_forbidden(self) -> Result<T> {
        match self {
            Ok(value) => Ok(value),
            Err(_) => Err(RESPONSE_ERROR_FORBIDDEN.clone().into()),
        }
    }

    fn or_internal_server_error(self) -> Result<T> {
        match self {
            Ok(value) => Ok(value),
            Err(_) => Err(RESPONSE_ERROR_INTERNAL_SERVER_ERROR.clone().into()),
        }
    }

    fn or_unauthorized(self) -> Result<T> {
        match self {
            Ok(value) => Ok(value),
            Err(_) => Err(RESPONSE_ERROR_UNAUTHORIZED.clone().into()),
        }
    }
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

                data.insert(application);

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
    headers: HeaderMap,
    ClientIp(client_ip): ClientIp,
    authorization: Option<TypedHeader<Authorization<Bearer>>>,
    State(schema): State<GraphqlSchema>,
    batch_request: GraphQLBatchRequest,
) -> Result<GraphQLResponse> {
    let app_token = headers
        .get(HEADER_X_APP_TOKEN)
        .or_forbidden()?
        .to_str()
        .or_forbidden()?;

    let application = commands::get_application_by_full_token(app_token)
        .await
        .or_forbidden()?;

    let l10n = headers
        .get(ACCEPT_LANGUAGE)
        .and_then(|value| value.to_str().ok())
        .and_then(|langs| langs.split(',').next())
        .map(|lang| L10n::from(lang.trim()))
        .unwrap_or_default();

    let mut batch_request = batch_request.into_inner().data(application).data(client_ip).data(l10n);

    if let Some(TypedHeader(Authorization(bearer))) = authorization {
        let token = bearer.token().to_owned();

        let session = commands::get_session_by_full_token(&token).await.or_unauthorized()?;
        let user = session.user().await.or_internal_server_error()?;

        batch_request = batch_request.data(session).data(user);
    }

    Ok(schema.execute_batch(batch_request).await.into())
}
