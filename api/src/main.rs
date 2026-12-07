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
use opentelemetry_instrumentation_tower::http::server::LayerBuilder;
use tokio::net::TcpListener;
use tokio::signal::unix::SignalKind;
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::cors::{Any, CorsLayer};

use bofe_core::graphql::{GraphqlSchema, GraphqlSchemaExt};
use tracing::info;

use crate::config::API_CONFIG;
use crate::constants::HEADER_X_APP_TOKEN;
use crate::handlers::*;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let tracing_guard = bofe_core::tracing::start_tracing_subscriber("bofe-api");

    info!("Starting API");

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
        .layer(CatchPanicLayer::new())
        .layer(LayerBuilder::builder().with_metrics(false).build()?)
        .layer(cors_layer)
        .layer(API_CONFIG.client_ip_source.clone().into_extension());

    let api_address = &API_CONFIG.address;

    let listener = TcpListener::bind(&api_address).await?;

    info!("Listening on http://{api_address}");

    let mut sigint = tokio::signal::unix::signal(SignalKind::interrupt())?;
    let mut sigterm = tokio::signal::unix::signal(SignalKind::terminate())?;

    axum::serve(listener, router.into_make_service_with_connect_info::<SocketAddr>())
        .with_graceful_shutdown(async move {
            info!("API started");

            tokio::select! {
                _ = tokio::signal::ctrl_c() => info!("Received Ctrl+C"),
                _ = sigint.recv() => info!("Received SIGINT."),
                _ = sigterm.recv() => info!("Received SIGTERM."),
            };

            info!("Shutting down API...");
        })
        .await?;

    info!("Shutdown complete");

    tracing_guard.shutdown();

    Ok(())
}
