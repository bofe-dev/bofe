mod extract;
mod http_errors;

use axum::http::HeaderMap;
use axum::http::header::ACCEPT_LANGUAGE;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::{Authorization, HeaderMapExt as AxumHeaderMapExt};

pub use extract::{Resources, extract_user_from_request};
pub use http_errors::OrHttpError;

use bofe_core::locales::L10n;

use crate::constants::{HEADER_X_APP_TOKEN, HEADER_X_FILE_APP_TOKEN};

pub trait HeaderMapExt {
    fn application_token(&self) -> Option<&str>;

    fn authorization_bearer(&self) -> Option<Authorization<Bearer>>;

    fn file_application_token(&self) -> Option<&str>;

    fn l10n(&self) -> L10n;
}

impl HeaderMapExt for HeaderMap {
    fn application_token(&self) -> Option<&str> {
        self.get(HEADER_X_APP_TOKEN).and_then(|value| value.to_str().ok())
    }

    fn authorization_bearer(&self) -> Option<Authorization<Bearer>> {
        self.typed_get::<Authorization<Bearer>>()
    }

    fn file_application_token(&self) -> Option<&str> {
        self.get(HEADER_X_FILE_APP_TOKEN).and_then(|value| value.to_str().ok())
    }

    fn l10n(&self) -> L10n {
        self.get(ACCEPT_LANGUAGE)
            .and_then(|value| value.to_str().ok())
            .and_then(|langs| langs.split(',').next())
            .map(|lang| L10n::from(lang.trim()))
            .unwrap_or_default()
    }
}
