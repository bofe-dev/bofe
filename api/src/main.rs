mod config;
mod constants;
mod handlers;
mod helpers;

use std::net::SocketAddr;

use async_graphql::extensions::apollo_persisted_queries::{ApolloPersistedQueries, LruCacheStorage};
use async_graphql::extensions::{ApolloTracing, Logger};
use axum::Router;
use axum::http::Method;
use axum::http::header::*;
use axum::routing::{get, post};
use axum_tracing_opentelemetry::middleware::{OtelAxumLayer, OtelInResponseLayer};
use tokio::net::TcpListener;
use tower_http::cors::{Any, CorsLayer};

use bofe_core::graphql::{GraphqlSchema, GraphqlSchemaExt};
use tower_http::trace::TraceLayer;

use crate::config::API_CONFIG;
use crate::constants::HEADER_X_APP_TOKEN;
use crate::handlers::*;

#[tokio::main]
async fn main() {
    let _guard = bofe_core::tracing::start_tracing_subscriber("bofe-api");

    let mut graphql_schema_builder = GraphqlSchema::builder()
        .extension(ApolloPersistedQueries::new(LruCacheStorage::new(1024)))
        .extension(Logger);

    graphql_schema_builder = if !cfg!(debug_assertions) {
        graphql_schema_builder.disable_introspection()
    } else {
        graphql_schema_builder.extension(ApolloTracing)
    };

    let graphql_schema = graphql_schema_builder.finish();

    let cors_layer = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([
            ACCEPT,
            ACCEPT_ENCODING,
            ACCEPT_LANGUAGE,
            AUTHORIZATION,
            CONNECTION,
            CONTENT_LENGTH,
            CONTENT_TYPE,
            HEADER_X_APP_TOKEN,
            HOST,
            ORIGIN,
            REFERER,
            USER_AGENT,
        ]);

    let router = Router::new()
        .route("/", get(get_index))
        .route("/graphql", post(post_graphql))
        .route("/webhooks/polar", post(post_webhook_polar))
        .route("/ws", get(get_graphql_ws))
        .route("/files/{id}", get(get_file))
        .route("/files/{id}/thumbnail", get(get_file_thumbnail))
        .route("/files/{id}/trashed", get(get_trashed_file_thumbnail))
        .route("/users/{id}/avatar-image", get(get_user_avatar_image))
        .route(
            "/users/{id}/avatar-image/thumbnail",
            get(get_user_avatar_image_thumbnail),
        )
        .with_state(graphql_schema)
        .layer(TraceLayer::new_for_http())
        .layer(OtelAxumLayer::default())
        .layer(OtelInResponseLayer)
        .layer(cors_layer)
        .layer(API_CONFIG.client_ip_source.clone().into_extension());

    let api_address = &API_CONFIG.address;

    let listener = TcpListener::bind(&api_address).await.unwrap();

    tracing::info!("Listening on http://{api_address}");

    axum::serve(listener, router.into_make_service_with_connect_info::<SocketAddr>())
        .await
        .unwrap();
}
