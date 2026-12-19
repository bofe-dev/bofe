mod blob_file_type;
mod country_code;
mod polar_enums;

use std::str::FromStr;

use fluent_templates::{LanguageIdentifier, langid};
use serde::{Deserialize, Serialize};

pub use blob_file_type::{BlobFileType, BlobKind};
pub use country_code::CountryCode;
pub use polar_enums::{PolarCheckoutSessionStatus, PolarWebhookEventType};

use crate::locales::L10n;

#[cfg_attr(test, derive(strum::EnumIter, Debug))]
#[derive(sqlx::Type, strum::Display, Clone, Copy, Eq, PartialEq)]
#[sqlx(type_name = "confirmation_action", rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
pub enum ConfirmationAction {
    ResetPassword,
    VerifyEmail,
    VerifyLogin,
}

#[derive(strum::Display, Clone)]
#[strum(serialize_all = "UPPERCASE")]
pub enum CurrencyCode {
    USD,
}

impl FromStr for CurrencyCode {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.to_uppercase().as_str() {
            "USD" => Ok(Self::USD),
            _ => Err(format!("Unknown currency code: {}", value)),
        }
    }
}

#[cfg_attr(test, derive(strum::EnumIter, Debug))]
#[derive(async_graphql::Enum, sqlx::Type, Clone, Copy, Default, Deserialize, Eq, PartialEq, Serialize)]
#[sqlx(type_name = "file_node_visibility", rename_all = "lowercase")]
pub enum FileNodeVisibility {
    #[default]
    Private,
    Users,
    Public,
}

impl FileNodeVisibility {
    pub fn is_allowed_for_child(&self, visibility: Self) -> bool {
        match self {
            Self::Private => visibility == Self::Private,
            Self::Users => [Self::Private, Self::Users].contains(&visibility),
            Self::Public => true,
        }
    }
}

#[cfg_attr(test, derive(strum::EnumIter, Debug))]
#[derive(async_graphql::Enum, sqlx::Type, Clone, Copy, Default, Deserialize, Eq, PartialEq, Serialize)]
#[sqlx(type_name = "language_code", rename_all = "lowercase")]
pub enum LanguageCode {
    #[default]
    En,
    Es,
}

impl From<&str> for LanguageCode {
    fn from(value: &str) -> Self {
        let lang = value.split('-').next().unwrap_or(value).to_lowercase();

        match lang.as_str() {
            "es" => Self::Es,
            _ => Self::En,
        }
    }
}

impl LanguageCode {
    pub fn lang_id(&self) -> LanguageIdentifier {
        match self {
            LanguageCode::En => langid!("en"),
            LanguageCode::Es => langid!("es"),
        }
    }

    pub fn to_l10n(self) -> L10n {
        L10n::from(self)
    }
}
