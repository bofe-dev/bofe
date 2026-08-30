use chrono::{DateTime, NaiveDate, Utc};
use fake::Fake;
use fake::faker::chrono::en::DateTimeBefore;
use fake::faker::internet::en::{FreeEmail, Password, Username};
use fake::faker::name::en::Name;
use fake::uuid::UUIDv4;
use rand::seq::IteratorRandom;
use strum::IntoEnumIterator;
use uuid::Uuid;

use crate::commands;
use crate::enums::{CountryCode, LanguageCode};
use crate::models::{Application, User};
use crate::params::{ApplicationParams, UserParams};

pub fn fake_birthdate() -> NaiveDate {
    DateTimeBefore(Utc::now()).fake::<DateTime<Utc>>().date_naive()
}

pub fn fake_country_code() -> CountryCode {
    CountryCode::iter().choose(&mut rand::rng()).unwrap()
}

pub fn fake_email() -> String {
    FreeEmail().fake_with_rng(&mut rand::rng())
}

pub fn fake_language_code() -> LanguageCode {
    LanguageCode::iter().choose(&mut rand::rng()).unwrap()
}

pub fn fake_name() -> String {
    let mut name: String = Name().fake_with_rng(&mut rand::rng());

    name.truncate(255);

    name
}

pub fn fake_password() -> String {
    Password(6..255).fake_with_rng(&mut rand::rng())
}

pub fn fake_username() -> String {
    let mut username: String = Username().fake_with_rng(&mut rand::rng());

    username.truncate(16);

    username
}

pub fn fake_uuid() -> Uuid {
    UUIDv4.fake_with_rng(&mut rand::rng())
}

pub async fn insert_test_application<'a>() -> Application<'a> {
    let name = fake_name();

    commands::insert_application(ApplicationParams { name, expires_at: None })
        .await
        .expect("Could not insert application")
}

pub async fn insert_test_user<'a>() -> User<'a> {
    let username = fake_username();
    let email = fake_email();
    let password = fake_password();
    let full_name = fake_name();
    let birthdate = fake_birthdate();
    let language_code = fake_language_code();
    let country_code = fake_country_code();

    commands::insert_user(UserParams {
        username,
        email,
        password,
        full_name,
        birthdate,
        language_code: Some(language_code),
        country_code,
    })
    .await
    .expect("Could not insert user")
}
