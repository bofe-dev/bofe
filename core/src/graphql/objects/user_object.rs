use async_graphql::{ID, Object};
use chrono::{DateTime, NaiveDate, Utc};

use crate::enums::{CountryCode, LanguageCode};
use crate::models::User;

pub struct UserObject<'a>(pub User<'a>);

#[Object]
impl UserObject<'_> {
    async fn id(&self) -> ID {
        self.0.id.into()
    }

    async fn username(&self) -> &str {
        &self.0.username
    }

    async fn email(&self) -> &str {
        &self.0.email
    }

    async fn initials(&self) -> String {
        self.0.initials()
    }

    async fn display_name(&self) -> &str {
        &self.0.display_name
    }

    async fn full_name(&self) -> &str {
        &self.0.full_name
    }

    async fn birthdate(&self) -> NaiveDate {
        self.0.birthdate
    }

    async fn language_code(&self) -> LanguageCode {
        self.0.language_code
    }

    async fn country_code(&self) -> CountryCode {
        self.0.country_code
    }

    async fn created_at(&self) -> DateTime<Utc> {
        self.0.created_at
    }

    async fn updated_at(&self) -> Option<DateTime<Utc>> {
        self.0.updated_at
    }
}
