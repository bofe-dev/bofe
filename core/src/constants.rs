use std::borrow::Cow;
use std::sync::LazyLock;

use validator::ValidationError;

pub const CACHE_PREFIX_GET_APPLICATION_BY_ID: &str = "get_application_by_id";
pub const CACHE_PREFIX_GET_APPLICATION_BY_TOKEN: &str = "get_application_by_token";

pub static ERROR_CANT_BE_BLANK: LazyLock<ValidationError> =
    LazyLock::new(|| ValidationError::new("cant-be-blank").with_message(Cow::Borrowed("Can't be blank")));
pub static ERROR_IS_INVALID: LazyLock<ValidationError> =
    LazyLock::new(|| ValidationError::new("invalid").with_message(Cow::Borrowed("Is invalid")));
