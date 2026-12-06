use axum::body::Body;
use axum::extract::{Path, Query};
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE};
use axum::response::{IntoResponse, Result};
use bofe_core::commands;
use serde::Deserialize;
use tokio_util::io::ReaderStream;
use uuid::Uuid;

use crate::constants::RESPONSE_ERROR_BAD_REQUEST;
use crate::helpers::OrHttpError;

#[derive(Deserialize)]
pub struct UserAvatarThumbnailQuery {
    width: Option<u16>,
    height: Option<u16>,
}

#[allow(clippy::result_large_err)]
#[tracing::instrument(skip_all)]
pub async fn get_user_avatar_image(Path(id): Path<Uuid>) -> Result<impl IntoResponse> {
    let user = commands::get_user_by_id(id).await.or_not_found()?;
    let blob = user
        .avatar_image_blob()
        .await
        .or_internal_server_error()?
        .or_not_found()?;
    let blob_file = blob.open_file().await.or_internal_server_error()?;
    let reader_stream = ReaderStream::new(blob_file);
    let file_body = Body::from_stream(reader_stream);

    let response_headers = [
        (CONTENT_TYPE, blob.file_type.to_string()),
        (CONTENT_LENGTH, blob.size_bytes.to_string()),
        (
            CONTENT_DISPOSITION,
            format!("inline; filename=\"avatar.{}\"", blob.file_type.extension()),
        ),
    ];

    Ok((response_headers, file_body))
}

#[allow(clippy::result_large_err)]
#[tracing::instrument(skip_all)]
pub async fn get_user_avatar_image_thumbnail(
    Path(id): Path<Uuid>,
    Query(params): Query<UserAvatarThumbnailQuery>,
) -> Result<impl IntoResponse> {
    let user = commands::get_user_by_id(id).await.or_not_found()?;
    let blob = user
        .avatar_image_blob()
        .await
        .or_internal_server_error()?
        .or_not_found()?;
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

    let thumbnail_file = blob
        .open_thumbnail_file(width, height)
        .await
        .or_internal_server_error()?;
    let file_size = thumbnail_file.metadata().await.or_internal_server_error()?.len();
    let reader_stream = ReaderStream::new(thumbnail_file);
    let file_body = Body::from_stream(reader_stream);

    let response_headers = [
        (CONTENT_TYPE, file_type.to_string()),
        (CONTENT_LENGTH, file_size.to_string()),
        (
            CONTENT_DISPOSITION,
            format!("inline; filename=\"avatar_{width}x{height}.{}\"", file_type.extension()),
        ),
    ];

    Ok((response_headers, file_body))
}
