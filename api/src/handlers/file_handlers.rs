use axum::body::Body;
use axum::extract::{Path, Query};
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE};
use axum::response::{IntoResponse, Result};
use bofe_core::models::{Application, FileApplication, FileSession, Session};
use serde::Deserialize;
use tokio_util::io::ReaderStream;

use bofe_core::commands;
use uuid::Uuid;

use crate::constants::RESPONSE_ERROR_BAD_REQUEST;
use crate::helpers::{OrHttpError, Resources, extract_user_from_request};

#[derive(Deserialize)]
pub struct FileQuery {
    app_token: Option<String>,
    file_app_token: Option<String>,
    download: Option<bool>,
}

#[derive(Deserialize)]
pub struct ThumbnailQuery {
    app_token: Option<String>,
    file_app_token: Option<String>,
    width: Option<u16>,
    height: Option<u16>,
}

#[allow(clippy::result_large_err)]
#[tracing::instrument(skip_all)]
pub async fn get_file(
    resources_opt: Option<Resources<(Application<'static>, Option<Session<'static>>)>>,
    file_resources_opt: Option<Resources<(FileApplication<'static>, Option<FileSession<'static>>)>>,
    Path(id): Path<Uuid>,
    Query(params): Query<FileQuery>,
) -> Result<impl IntoResponse> {
    let user_opt = extract_user_from_request(
        resources_opt,
        file_resources_opt,
        params.app_token,
        params.file_app_token,
    )
    .await?;

    let file_node = commands::get_file_by_id(id)
        .await
        .and_then(|f| f.with_visibility_to(user_opt.as_ref()))
        .or_not_found()?;

    let blob = file_node
        .blob()
        .await
        .or_internal_server_error()?
        .or_internal_server_error()?;
    let blob_file = blob.open_file().await.or_internal_server_error()?;
    let reader_stream = ReaderStream::new(blob_file);
    let file_body = Body::from_stream(reader_stream);

    let resp_headers = [
        (CONTENT_TYPE, blob.file_type.to_string()),
        (CONTENT_LENGTH, blob.size_bytes.to_string()),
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

    Ok((resp_headers, file_body))
}

#[allow(clippy::result_large_err)]
#[tracing::instrument(skip_all)]
pub async fn get_file_thumbnail(
    resources_opt: Option<Resources<(Application<'static>, Option<Session<'static>>)>>,
    file_resources_opt: Option<Resources<(FileApplication<'static>, Option<FileSession<'static>>)>>,
    Path(id): Path<Uuid>,
    Query(params): Query<ThumbnailQuery>,
) -> Result<impl IntoResponse> {
    let user_opt = extract_user_from_request(
        resources_opt,
        file_resources_opt,
        params.app_token,
        params.file_app_token,
    )
    .await?;

    let file_node = commands::get_file_by_id(id)
        .await
        .and_then(|f| f.with_visibility_to(user_opt.as_ref()))
        .or_not_found()?;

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

    let blob_thumbnail_file = blob
        .open_thumbnail_file(width, height)
        .await
        .or_internal_server_error()?;
    let file_size = blob_thumbnail_file.metadata().await.or_internal_server_error()?.len();
    let reader_stream = ReaderStream::new(blob_thumbnail_file);
    let file_body = Body::from_stream(reader_stream);

    let res_headers = [
        (CONTENT_TYPE, file_type.to_string()),
        (CONTENT_LENGTH, file_size.to_string()),
        (
            CONTENT_DISPOSITION,
            format!(
                "inline; filename=\"{}_{}x{}.{}\"",
                file_node.name_without_extension().await.or_internal_server_error()?,
                width,
                height,
                file_type.extension()
            ),
        ),
    ];

    Ok((res_headers, file_body))
}

#[allow(clippy::result_large_err)]
#[tracing::instrument(skip_all)]
pub async fn get_trashed_file_thumbnail(
    resources_opt: Option<Resources<(Application<'static>, Option<Session<'static>>)>>,
    file_resources_opt: Option<Resources<(FileApplication<'static>, Option<FileSession<'static>>)>>,
    Path(id): Path<Uuid>,
    Query(params): Query<ThumbnailQuery>,
) -> Result<impl IntoResponse> {
    let user_opt = extract_user_from_request(
        resources_opt,
        file_resources_opt,
        params.app_token,
        params.file_app_token,
    )
    .await?;

    let file_node = commands::get_trashed_file_by_id(id)
        .await
        .and_then(|f| f.with_visibility_to(user_opt.as_ref()))
        .or_not_found()?;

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

    let blob_thumbnail_file = blob
        .open_thumbnail_file(width, height)
        .await
        .or_internal_server_error()?;
    let file_size = blob_thumbnail_file.metadata().await.or_internal_server_error()?.len();
    let reader_stream = ReaderStream::new(blob_thumbnail_file);
    let file_body = Body::from_stream(reader_stream);

    let res_headers = [
        (CONTENT_TYPE, file_type.to_string()),
        (CONTENT_LENGTH, file_size.to_string()),
        (
            CONTENT_DISPOSITION,
            format!(
                "inline; filename=\"{}_{}x{}.{}\"",
                file_node.name_without_extension().await.or_internal_server_error()?,
                width,
                height,
                file_type.extension()
            ),
        ),
    ];

    Ok((res_headers, file_body))
}
