mod http_errors;

use axum::http::HeaderMap;
use axum::http::header::ACCEPT_LANGUAGE;
use axum::response::Result;
use axum_extra::TypedHeader;
use axum_extra::headers::Authorization;
use axum_extra::headers::authorization::Bearer;

use bofe_core::commands;
pub use http_errors::OrHttpError;

use bofe_core::locales::L10n;
use bofe_core::models::{Application, FileAccess, Session};

use crate::constants::{HEADER_X_APP_TOKEN, HEADER_X_FILE_TOKEN};

pub type AuthorizationBearer = TypedHeader<Authorization<Bearer>>;

pub trait HeaderMapExt {
    async fn application<'a>(&self) -> Result<Application<'a>>;

    #[allow(dead_code)]
    async fn application_opt<'a>(&self) -> Result<Option<Application<'a>>>;

    async fn file_access_opt<'a>(&self) -> Result<Option<FileAccess<'a>>>;

    fn l10n(&self) -> L10n;
}

impl HeaderMapExt for HeaderMap {
    async fn application<'a>(&self) -> Result<Application<'a>> {
        let full_token = self.get(HEADER_X_APP_TOKEN).or_forbidden()?.to_str().or_forbidden()?;

        commands::get_application_by_full_token(full_token).await.or_forbidden()
    }

    async fn application_opt<'a>(&self) -> Result<Option<Application<'a>>> {
        Ok(if let Some(header_value) = self.get(HEADER_X_APP_TOKEN) {
            let full_token = header_value.to_str().or_forbidden()?;

            Some(
                commands::get_application_by_full_token(full_token)
                    .await
                    .or_forbidden()?,
            )
        } else {
            None
        })
    }

    async fn file_access_opt<'a>(&self) -> Result<Option<FileAccess<'a>>> {
        Ok(if let Some(header_value) = self.get(HEADER_X_FILE_TOKEN) {
            let token = header_value.to_str().or_forbidden()?;

            Some(commands::get_file_access_by_token(token).await.or_forbidden()?)
        } else {
            None
        })
    }

    fn l10n(&self) -> L10n {
        self.get(ACCEPT_LANGUAGE)
            .and_then(|value| value.to_str().ok())
            .and_then(|langs| langs.split(',').next())
            .map(|lang| L10n::from(lang.trim()))
            .unwrap_or_default()
    }
}

pub trait AuthenticationExt {
    async fn session_opt<'a>(&self) -> Result<Option<Session<'a>>>;
}

impl AuthenticationExt for Option<AuthorizationBearer> {
    async fn session_opt<'a>(&self) -> Result<Option<Session<'a>>> {
        Ok(if let Some(TypedHeader(Authorization(bearer))) = self {
            let full_token = bearer.token().to_owned();

            Some(
                commands::get_session_by_full_token(&full_token)
                    .await
                    .or_unauthorized()?,
            )
        } else {
            None
        })
    }
}
