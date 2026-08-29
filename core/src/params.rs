use chrono::{NaiveDate, Utc};
use validator::{Validate, ValidationError};

use crate::constants::{ERROR_CANT_BE_BLANK, ERROR_IS_INVALID};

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
