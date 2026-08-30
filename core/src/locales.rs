use std::borrow::Cow;
use std::collections::HashMap;

use fluent_templates::{LanguageIdentifier, Loader};

pub use fluent_bundle::FluentValue;

use crate::enums::LanguageCode;

fluent_templates::static_loader! {
    static LOCALES = {
        locales: "../locales",
        fallback_language: "en"
    };
}

#[derive(Clone, Default)]
pub struct L10n(LanguageIdentifier);

impl From<LanguageCode> for L10n {
    fn from(code: LanguageCode) -> Self {
        Self(code.lang_id())
    }
}

impl From<&str> for L10n {
    fn from(lang: &str) -> Self {
        Self(LanguageCode::from(lang).lang_id())
    }
}

impl L10n {
    pub fn text(&self, text_id: &str) -> String {
        LOCALES.lookup(&self.0, text_id)
    }

    pub fn text_with_args(&self, text_id: &str, args: &HashMap<Cow<'static, str>, FluentValue>) -> String {
        LOCALES.lookup_with_args(&self.0, text_id, args)
    }
}
