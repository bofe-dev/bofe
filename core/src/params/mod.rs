mod polar_params;

use serde::{Deserialize, Serialize};
use time::Date;
use time::OffsetDateTime;
use url::Url;
use uuid::Uuid;
use validator::{Validate, ValidationError};

use crate::commands;
use crate::constants::*;
use crate::enums::{BlobFileType, CountryCode, FileNodeVisibility, LanguageCode};
use crate::types::ColorCode;

pub(crate) use polar_params::*;

#[derive(Validate)]
pub struct ApplicationParams {
    #[validate(
        custom(function = "validate_presence"),
        length(max = 255, message = "Must have at most 255 characters")
    )]
    pub name: String,
    pub deprecate: bool,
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

#[derive(Deserialize, Validate)]
pub struct FileApplicationParams {
    #[validate(
        custom(function = "validate_presence"),
        length(max = 255, message = "Must have at most 255 characters")
    )]
    pub name: String,
    pub url: Url,
    #[validate(length(min = 1, message = "Must have at least 1 item"))]
    pub accepted_files: Vec<FileApplicationAcceptedFileParams>,
    pub can_create: bool,
    pub can_update: bool,
    pub deprecate: bool,
}

#[derive(Deserialize, Serialize, Validate)]
pub struct FileApplicationAcceptedFileParams {
    pub file_type: BlobFileType,
    #[validate(length(min = 1, message = "Must have at least 1 item"))]
    pub extensions: Vec<String>,
}

#[derive(async_graphql::InputObject, Validate)]
pub struct FolderParams {
    pub parent_id: Option<Uuid>,
    #[validate(
        custom(function = "validate_presence"),
        length(max = 255, message = "Must have at most 255 characters"),
        regex(path = *REGEX_FILE_NAME, message = "Is invalid")
    )]
    pub name: String,
    #[graphql(default)]
    pub label_ids: Vec<Uuid>,
    pub visibility: FileNodeVisibility,
}

#[derive(async_graphql::InputObject, Validate)]
pub(crate) struct LabelParams {
    #[validate(
        custom(function = "validate_presence"),
        length(max = 255, message = "Must have at most 255 characters")
    )]
    pub name: String,
    pub color_code: ColorCode,
}

#[derive(async_graphql::InputObject, Validate)]
pub(crate) struct ResetPasswordParams {
    #[validate(
        custom(function = "validate_presence"),
        length(max = 255, message = "Must have at most 255 characters")
    )]
    pub username_or_email: String,
}

#[derive(async_graphql::InputObject, Validate)]
pub(crate) struct SessionParams {
    #[validate(
        custom(function = "validate_presence"),
        length(max = 255, message = "Must have at most 255 characters")
    )]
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
pub struct UpdateFileNodeParams {
    #[validate(
        custom(function = "validate_presence"),
        length(max = 255, message = "Must have at most 255 characters"),
        regex(path = *REGEX_FILE_NAME, message = "Is invalid")
    )]
    pub name: String,
    #[graphql(default)]
    pub label_ids: Vec<Uuid>,
    pub visibility: FileNodeVisibility,
}

#[derive(async_graphql::InputObject, Validate)]
pub struct UpdateProfileParams {
    #[validate(
        custom(function = "validate_presence"),
        length(max = 255, message = "Must have at most 255 characters")
    )]
    pub full_name: String,
    #[validate(
        custom(function = "validate_presence"),
        length(max = 255, message = "Must have at most 255 characters")
    )]
    pub display_name: String,
    #[validate(custom(function = "validate_birthdate"))]
    pub birthdate: Date,
    pub language_code: LanguageCode,
    pub country_code: CountryCode,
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
    pub birthdate: Date,
    #[graphql(default_with = "LanguageCode::default()")]
    pub language_code: LanguageCode,
    pub country_code: CountryCode,
}

fn validate_birthdate(value: &Date) -> Result<(), ValidationError> {
    if value > &OffsetDateTime::now_utc().date() {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update_profile_params_reject_future_birthdate() {
        let params = UpdateProfileParams {
            full_name: "Test User".to_owned(),
            display_name: "Test".to_owned(),
            birthdate: OffsetDateTime::now_utc().date().next_day().unwrap(),
            language_code: LanguageCode::En,
            country_code: CountryCode::AR,
        };

        assert!(params.validate().is_err());
    }
}
