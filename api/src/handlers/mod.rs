mod file_handlers;
mod graphql_handlers;

use axum::Json;
use axum::response::IntoResponse;

use bofe_core::Info;

pub use file_handlers::{get_file, get_file_thumbnail, get_trashed_file_thumbnail};
pub use graphql_handlers::{get_graphql_ws, post_graphql};

pub async fn get_index() -> impl IntoResponse {
    Json(Info::default())
}
