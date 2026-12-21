use std::borrow::Cow;
use std::sync::LazyLock;

use jwt_simple::prelude::{DEFAULT_TIME_TOLERANCE_SECS, Duration};
use regex::Regex;
use validator::ValidationError;

pub const BLACKLISTED_USERNAMES: [&str; 26] = [
    "admin",
    "administrator",
    "avatar",
    "api",
    "create",
    "delete",
    "edit",
    "email",
    "file",
    "files",
    "folder",
    "folders",
    "graphql",
    "login",
    "logout",
    "new",
    "password",
    "profile",
    "register",
    "remove",
    "search",
    "settings",
    "superuser",
    "update",
    "user",
    "users",
];

pub const CACHE_PREFIX_DECODE_APPLICATION_TOKEN: &str = "decode_application_token";
pub const CACHE_PREFIX_DECODE_FILE_APPLICATION_TOKEN: &str = "decode_file_application_token";
pub const CACHE_PREFIX_EXTRACT_APPLICATION_ID_FROM_ENCRYPTED_TOKEN: &str =
    "extract_application_id_from_encrypted_token";
pub const CACHE_PREFIX_EXTRACT_APPLICATION_ID_FROM_TOKEN: &str = "extract_application_id_from_token";
pub const CACHE_PREFIX_EXTRACT_FILE_APPLICATION_ID_FROM_TOKEN: &str = "extract_file_application_id_from_token";
pub const CACHE_PREFIX_EXTRACT_FILE_APPLICATION_ID_FROM_ENCRYPTED_TOKEN: &str =
    "extract_file_application_id_from_encrypted_token";
pub const CACHE_PREFIX_FILE_NODE_IS_TRASHED: &str = "file_node_is_trashed";
pub const CACHE_PREFIX_GET_APPLICATION_BY_ID: &str = "get_application_by_id";
pub const CACHE_PREFIX_GET_FAVORITE_BY_USER_AND_FILE_NODE: &str = "get_favorite_by_user_and_file_node";
pub const CACHE_PREFIX_GET_FAVORITES: &str = "get_favorites";
pub const CACHE_PREFIX_GET_LABELS: &str = "get_labels";
pub const CACHE_PREFIX_GET_FILE_APPLICATION_BY_ID: &str = "get_file_application_by_id";
pub const CACHE_PREFIX_GET_BLOB_BY_ID: &str = "get_blob_by_id";
pub const CACHE_PREFIX_GET_FILE_NODES: &str = "get_file_nodes";
pub const CACHE_PREFIX_GET_FILE_NODE_BY_ID: &str = "get_file_node_by_id";
pub const CACHE_PREFIX_GET_FILE_SESSION_BY_TOKEN: &str = "get_file_session_by_token";
pub const CACHE_PREFIX_GET_SESSION_BY_ID: &str = "get_session_by_id";
pub const CACHE_PREFIX_GET_SESSION_BY_TOKEN: &str = "get_session_by_token";
pub const CACHE_PREFIX_GET_USER_BY_ID: &str = "get_user_by_id";
pub const CACHE_PREFIX_GET_USER_BY_USERNAME: &str = "get_user_by_username";
pub const CACHE_PREFIX_GET_USER_BY_USERNAME_OR_EMAIL: &str = "get_user_by_username_or_email";
pub const CACHE_PREFIX_GET_USER_ID_BY_EMAIL: &str = "get_user_id_by_email";
pub const CACHE_PREFIX_GET_USER_ID_BY_USERNAME: &str = "get_user_id_by_username";
pub const CACHE_PREFIX_GET_USER_USED_SPACE: &str = "get_user_used_space";

pub static ERROR_ALREADY_EXISTS: LazyLock<ValidationError> =
    LazyLock::new(|| ValidationError::new("already-exists").with_message(Cow::Borrowed("Already exists")));
pub static ERROR_CANT_BE_BLANK: LazyLock<ValidationError> =
    LazyLock::new(|| ValidationError::new("cant-be-blank").with_message(Cow::Borrowed("Can't be blank")));
pub static ERROR_IS_INVALID: LazyLock<ValidationError> =
    LazyLock::new(|| ValidationError::new("invalid").with_message(Cow::Borrowed("Is invalid")));
pub static ERROR_PASSWORD_MUST_CHANGE: LazyLock<ValidationError> = LazyLock::new(|| {
    ValidationError::new("password-must-change").with_message(Cow::Borrowed("Must be different from current password"))
});

pub const KEY_TEXT_FAILED_TO_CANCEL_POLAR_SUBSCRIPTION: &str = "failed-to-cancel-polar-subscription";
pub const KEY_TEXT_FAILED_TO_CONFIRM_EMAIL: &str = "failed-to-confirm-email";
pub const KEY_TEXT_FAILED_TO_CONFIRM_PASSWORD_RESET: &str = "failed-to-confirm-password-reset";
pub const KEY_TEXT_FAILED_TO_CREATE_FAVORITE: &str = "failed-to-create-favorite";
pub const KEY_TEXT_FAILED_TO_CREATE_FILE_SESSION: &str = "failed-to-create-file-session";
pub const KEY_TEXT_FAILED_TO_CREATE_FOLDER: &str = "failed-to-create-folder";
pub const KEY_TEXT_FAILED_TO_CREATE_LABEL: &str = "failed-to-create-label";
pub const KEY_TEXT_FAILED_TO_CREATE_POLAR_CHECKOUT_SESSION: &str = "failed-to-create-polar-checkout-session";
pub const KEY_TEXT_FAILED_TO_CREATE_SESSION: &str = "failed-to-create-session";
pub const KEY_TEXT_FAILED_TO_CREATE_USER: &str = "failed-to-create-user";
pub const KEY_TEXT_FAILED_TO_DELETE_FAVORITE: &str = "failed-to-delete-favorite";
pub const KEY_TEXT_FAILED_TO_DELETE_FILE_NODE: &str = "failed-to-delete-file-node";
pub const KEY_TEXT_FAILED_TO_DELETE_LABEL: &str = "failed-to-delete-label";
pub const KEY_TEXT_FAILED_TO_DELETE_SESSION: &str = "failed-to-delete-session";
pub const KEY_TEXT_FAILED_TO_EMPTY_TRASH: &str = "failed-to-empty-trash";
pub const KEY_TEXT_FAILED_TO_MOVE_FILE_NODE_TO_TRASH: &str = "failed-to-move-file-node-to-trash";
pub const KEY_TEXT_FAILED_TO_REFRESH_SESSION: &str = "failed-to-refresh-session";
pub const KEY_TEXT_FAILED_TO_RESTORE_FILE_NODE_FROM_TRASH: &str = "failed-to-restore-file-node-from-trash";
pub const KEY_TEXT_FAILED_TO_RESTORE_POLAR_SUBSCRIPTION: &str = "failed-to-restore-polar-subscription";
pub const KEY_TEXT_FAILED_TO_SEND_CONFIRMATION: &str = "failed-to-send-confirmation";
pub const KEY_TEXT_FAILED_TO_UPDATE_EMAIL: &str = "failed-to-update-email";
pub const KEY_TEXT_FAILED_TO_UPDATE_FILE_NODE: &str = "failed-to-update-file-node";
pub const KEY_TEXT_FAILED_TO_UPDATE_PASSWORD: &str = "failed-to-update-password";
pub const KEY_TEXT_FAILED_TO_UPDATE_TOTAL_SPACE: &str = "failed-to-update-total-space";
pub const KEY_TEXT_FAILED_TO_UPDATE_USER_PROFILE: &str = "failed-to-update-user-profile";
pub const KEY_TEXT_FAILED_TO_UPLOAD_FILE: &str = "failed-to-upload-file";

pub static REGEX_COLOR_CODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\A#[[:xdigit:]]{3,6}\z").unwrap());
pub static REGEX_FILE_NAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\A[^\/:*?"<>|]{1, 255}\z"#).unwrap());
pub static REGEX_USERNAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\A[-_.]?([[:alnum:]]+[-_.]?)+\z").unwrap());

pub const JWT_TOKEN_TIME_TOLERANCE: Duration = Duration::from_secs(DEFAULT_TIME_TOLERANCE_SECS);
