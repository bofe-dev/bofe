use axum::Json;
use axum::extract::{FromRequestParts, OptionalFromRequestParts};
use axum::http::StatusCode;
use axum::http::request::Parts;
use axum::response::Result;
use axum_extra::headers::Authorization;

use bofe_core::commands;
use bofe_core::models::{Application, FileApplication, FileSession, Session, User};
use serde::Deserialize;

use crate::constants::{RESPONSE_ERROR_FORBIDDEN, RESPONSE_ERROR_UNAUTHORIZED};

use super::{HeaderMapExt, OrHttpError};
pub struct Resources<T>(pub T);

impl<S> FromRequestParts<S> for Resources<(Application<'_>, Option<Session<'_>>)>
where
    S: Sync,
{
    type Rejection = (StatusCode, Json<serde_json::Value>);

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let (application, mut session_opt) = tokio::try_join!(
            async {
                let Some(application_token) = parts.headers.application_token() else {
                    return Err(RESPONSE_ERROR_FORBIDDEN.clone());
                };

                commands::get_application_by_token(application_token)
                    .await
                    .map_err(|_| RESPONSE_ERROR_FORBIDDEN.clone())
            },
            async {
                let Some(Authorization(bearer)) = parts.headers.authorization_bearer() else {
                    return Ok(None);
                };

                let token = bearer.token().to_owned();

                commands::get_session_by_token(&token)
                    .await
                    .map(Some)
                    .map_err(|_| RESPONSE_ERROR_UNAUTHORIZED.clone())
            }
        )?;

        if let Some(session) = session_opt {
            session_opt = Some(
                session
                    .with_application(&application)
                    .map_err(|_| RESPONSE_ERROR_UNAUTHORIZED.clone())?,
            );
        }

        Ok(Resources((application, session_opt)))
    }
}

impl<S> OptionalFromRequestParts<S> for Resources<(Application<'_>, Option<Session<'_>>)>
where
    S: Sync,
{
    type Rejection = (StatusCode, Json<serde_json::Value>);

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Option<Self>, Self::Rejection> {
        let (application_opt, mut session_opt) = tokio::try_join!(
            async {
                let Some(application_token) = parts.headers.application_token() else {
                    return Ok(None);
                };

                commands::get_application_by_token(application_token)
                    .await
                    .map(Some)
                    .map_err(|_| RESPONSE_ERROR_FORBIDDEN.clone())
            },
            async {
                let Some(Authorization(bearer)) = parts.headers.authorization_bearer() else {
                    return Ok(None);
                };

                let token = bearer.token().to_owned();

                commands::get_session_by_token(&token)
                    .await
                    .map(Some)
                    .map_err(|_| RESPONSE_ERROR_UNAUTHORIZED.clone())
            }
        )?;

        Ok(if let Some(application) = application_opt {
            if let Some(session) = session_opt {
                session_opt = Some(
                    session
                        .with_application(&application)
                        .map_err(|_| RESPONSE_ERROR_UNAUTHORIZED.clone())?,
                );
            }

            Some(Resources((application, session_opt)))
        } else {
            None
        })
    }
}

impl<S> OptionalFromRequestParts<S> for Resources<(FileApplication<'_>, Option<FileSession<'_>>)>
where
    S: Sync,
{
    type Rejection = (StatusCode, Json<serde_json::Value>);

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Option<Self>, Self::Rejection> {
        let (file_application_opt, mut file_session_opt) = tokio::try_join!(
            async {
                let Some(file_application_token) = parts.headers.file_application_token() else {
                    return Ok(None);
                };

                commands::get_file_application_by_token(file_application_token)
                    .await
                    .map(Some)
                    .map_err(|_| RESPONSE_ERROR_FORBIDDEN.clone())
            },
            async {
                let Some(Authorization(bearer)) = parts.headers.authorization_bearer() else {
                    return Ok(None);
                };

                let token = bearer.token().to_owned();

                commands::get_file_session_by_token(&token)
                    .await
                    .map(Some)
                    .map_err(|_| RESPONSE_ERROR_UNAUTHORIZED.clone())
            }
        )?;

        Ok(if let Some(file_application) = file_application_opt {
            if let Some(file_session) = file_session_opt {
                file_session_opt = Some(
                    file_session
                        .with_file_application(&file_application)
                        .map_err(|_| RESPONSE_ERROR_UNAUTHORIZED.clone())?,
                );
            }

            Some(Resources((file_application, file_session_opt)))
        } else {
            None
        })
    }
}

#[derive(Deserialize)]
struct AppClaims {
    session_token: Option<String>,
}

#[derive(Deserialize)]
struct FileAppClaims {
    file_session_token: Option<String>,
}

#[allow(clippy::result_large_err)]
pub async fn extract_user_from_request<'a>(
    resource_opt: Option<Resources<(Application<'_>, Option<Session<'_>>)>>,
    file_resource_opt: Option<Resources<(FileApplication<'_>, Option<FileSession<'_>>)>>,
    app_encrypted_token: Option<String>,
    file_app_encrypted_token: Option<String>,
) -> Result<Option<User<'a>>> {
    Ok(if let Some(Resources((_, session_opt))) = resource_opt {
        if let Some(session) = session_opt {
            Some(session.user().await.or_internal_server_error()?)
        } else {
            None
        }
    } else if let Some(Resources((_, file_session_opt))) = file_resource_opt {
        if let Some(session) = file_session_opt {
            Some(session.user().await.or_internal_server_error()?)
        } else {
            None
        }
    } else if let Some(encrypted_token) = app_encrypted_token {
        let (application, app_claims) = commands::get_application_by_encrypted_token::<AppClaims>(&encrypted_token)
            .await
            .or_forbidden()?;

        if let Some(token) = app_claims.session_token {
            Some(
                commands::get_session_by_token(&token)
                    .await
                    .and_then(|s| s.with_application(&application))
                    .or_unauthorized()?
                    .user()
                    .await
                    .or_internal_server_error()?,
            )
        } else {
            None
        }
    } else if let Some(encrypted_token) = file_app_encrypted_token {
        let (file_application, file_app_claims) =
            commands::get_file_application_by_encrypted_token::<FileAppClaims>(&encrypted_token)
                .await
                .or_forbidden()?;

        if let Some(token) = file_app_claims.file_session_token {
            Some(
                commands::get_file_session_by_token(&token)
                    .await
                    .and_then(|s| s.with_file_application(&file_application))
                    .or_unauthorized()?
                    .user()
                    .await
                    .or_internal_server_error()?,
            )
        } else {
            None
        }
    } else {
        None
    })
}
