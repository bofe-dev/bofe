use fluent_templates::{LanguageIdentifier, langid};
use serde::{Deserialize, Serialize};

mod blob_file_type;
mod country_code;

pub use blob_file_type::BlobFileType;
pub use country_code::CountryCode;

use crate::locales::L10n;

#[derive(sqlx::Type, Clone, Deserialize, Eq, PartialEq, Serialize)]
#[sqlx(type_name = "application_scope", rename_all = "snake_case")]
pub enum ApplicationScope {
    All,
    WriteFile,
}

impl From<&String> for ApplicationScope {
    fn from(value: &String) -> Self {
        match value.to_lowercase().trim() {
            "all" => Self::All,
            "write_file" => Self::WriteFile,
            _ => panic!(),
        }
    }
}

#[cfg_attr(test, derive(strum::EnumIter, Debug))]
#[derive(sqlx::Type, strum::Display, Clone, Copy, Eq, PartialEq)]
#[sqlx(type_name = "confirmation_action", rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
pub enum ConfirmationAction {
    Email,
    Login,
    PasswordReset,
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
