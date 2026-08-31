use chrono::{NaiveDate, Utc};
use uuid::Uuid;
use validator::{Validate, ValidationError};

use crate::commands;
use crate::constants::{
    BLACKLISTED_USERNAMES, ERROR_ALREADY_EXISTS, ERROR_CANT_BE_BLANK, ERROR_IS_INVALID, REGEX_USERNAME,
};
use crate::enums::{CountryCode, LanguageCode};

#[derive(Validate)]
pub struct ApplicationParams {
    #[validate(
        custom(function = "validate_presence"),
        length(max = 255, message = "Must have at most 255 characters")
    )]
    pub name: String,
    #[validate(custom(function = "validate_expires_at"))]
    pub expires_at: Option<NaiveDate>,
}

#[derive(async_graphql::InputObject, Validate)]
pub struct ConfirmationParams {
    pub id: Uuid,
    #[graphql(secret)]
    #[validate(
        custom(function = "validate_presence"),
        length(max = 255, message = "Must have at most 255 characters")
    )]
    pub code: String,
}

#[derive(async_graphql::InputObject, Validate)]
pub(crate) struct ResetPasswordParams {
    #[validate(length(min = 1, max = 255, message = "Must have between 1 and 255 characters"))]
    pub username_or_email: String,
}

#[derive(async_graphql::InputObject, Validate)]
pub(crate) struct SessionParams {
    #[validate(length(min = 1, max = 255, message = "Must have between 1 and 255 characters"))]
    pub username_or_email: String,
    #[graphql(secret)]
    #[validate(length(min = 1, max = 255, message = "Must have between 1 and 255 characters"))]
    pub password: String,
}

#[derive(async_graphql::InputObject, Validate)]
pub struct UpdateEmailParams {
    #[validate(
        length(min = 5, max = 255, message = "Must have between 5 and 255 characters"),
        email(message = "Is invalid"),
        custom(function = "validate_email")
    )]
    pub email: String,
}

#[derive(async_graphql::InputObject, Validate)]
pub(crate) struct UpdatePasswordParams {
    #[graphql(secret)]
    #[validate(length(min = 1, max = 255, message = "Must have between 1 and 255 characters"))]
    pub current_password: String,
    #[graphql(secret)]
    #[validate(length(min = 6, max = 255, message = "Must have between 6 and 255 characters"))]
    pub new_password: String,
}

#[derive(async_graphql::InputObject, Validate)]
pub(crate) struct UserParams {
    #[validate(
        length(min = 3, max = 16, message = "Must have between 3 and 16 characters"),
        regex(path = *REGEX_USERNAME, message = "Is invalid"),
        custom(function = "validate_username")
    )]
    pub username: String,
    #[validate(
        length(min = 5, max = 255, message = "Must have between 5 and 255 characters"),
        email(message = "Is invalid"),
        custom(function = "validate_email")
    )]
    pub email: String,
    #[graphql(secret)]
    #[validate(length(min = 6, max = 255, message = "Must have between 6 and 255 characters"))]
    pub password: String,
    #[validate(
        custom(function = "validate_presence"),
        length(max = 255, message = "Must have at most 255 characters")
    )]
    pub full_name: String,
    #[validate(custom(function = "validate_birthdate"))]
    pub birthdate: NaiveDate,
    pub language_code: Option<LanguageCode>,
    pub country_code: CountryCode,
}

fn validate_birthdate(value: &NaiveDate) -> Result<(), ValidationError> {
    if *value > Utc::now().date_naive() {
        return Err(ERROR_IS_INVALID.clone());
    }

    Ok(())
}

fn validate_email(value: &str) -> Result<(), ValidationError> {
    if commands::block_on(commands::user_email_exists(value)) {
        return Err(ERROR_ALREADY_EXISTS.clone());
    }

    Ok(())
}

fn validate_expires_at(value: &NaiveDate) -> Result<(), ValidationError> {
    if *value <= Utc::now().date_naive() {
        return Err(ERROR_IS_INVALID.clone());
    }

    Ok(())
}

fn validate_presence(value: &str) -> Result<(), ValidationError> {
    if value.trim().is_empty() {
        return Err(ERROR_CANT_BE_BLANK.clone());
    }

    Ok(())
}

fn validate_username(value: &str) -> Result<(), ValidationError> {
    if Uuid::try_parse(value).is_ok() || BLACKLISTED_USERNAMES.contains(&value.to_lowercase().as_str()) {
        return Err(ERROR_IS_INVALID.clone());
    }

    if commands::block_on(commands::user_username_exists(value)) {
        return Err(ERROR_ALREADY_EXISTS.clone());
    }

    Ok(())
}
