use std::sync::LazyLock;

use axum::Json;
use axum::http::{HeaderName, StatusCode};

pub const HEADER_X_APP_TOKEN: HeaderName = HeaderName::from_static("x-app-token");

pub static RESPONSE_ERROR_FORBIDDEN: LazyLock<(StatusCode, Json<serde_json::Value>)> =
    LazyLock::new(|| (StatusCode::FORBIDDEN, Json(serde_json::json!({"message": "Forbidden"}))));
