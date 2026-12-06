mod file_handlers;
mod graphql_handlers;
mod user_handlers;
mod webhook_handlers;

use axum::Json;
use axum::response::IntoResponse;

use bofe_core::Info;

pub use file_handlers::{get_file, get_file_thumbnail, get_trashed_file_thumbnail};
pub use graphql_handlers::{get_graphql_ws, post_graphql};
pub use user_handlers::{get_user_avatar_image, get_user_avatar_image_thumbnail};
pub use webhook_handlers::post_webhook_polar;

#[tracing::instrument]
pub async fn get_index() -> impl IntoResponse {
    Json(Info::default())
}
