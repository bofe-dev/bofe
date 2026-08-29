use fluent_templates::{LanguageIdentifier, langid};

pub enum LanguageCode {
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
}
