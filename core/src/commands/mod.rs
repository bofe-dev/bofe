use std::fmt::Display;

use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use cached::async_sync::OnceCell;
use cached::{AsyncRedisCache, ConcurrentCachedAsync};
use rand::RngExt;
use rand::distr::Alphanumeric;
use rand::distr::uniform::SampleRange;
use serde::Serialize;
use serde::de::DeserializeOwned;
use validator::{ValidationError, ValidationErrors};

mod application_commands;
mod blob_commands;
mod blob_thumbnail_commands;
mod confirmation_commands;
mod favorite_commands;
mod file_application_commands;
mod file_node_commands;
mod file_node_index_commands;
mod file_node_insert_commands;
mod file_node_search_commands;
mod file_node_trash_commands;
mod file_node_update_commands;
mod file_session_commands;
mod label_commands;
mod polar_commands;
mod session_commands;
mod usage_billing_commands;
mod user_commands;
mod user_email_commands;
mod user_insert_commands;
mod user_password_commands;
mod user_profile_commands;
mod user_subscription_commands;

pub use application_commands::*;
pub(crate) use blob_commands::*;
pub(crate) use blob_thumbnail_commands::*;
pub use confirmation_commands::*;
pub(crate) use favorite_commands::*;
pub use file_application_commands::*;
pub use file_node_commands::*;
pub(crate) use file_node_index_commands::*;
pub(crate) use file_node_insert_commands::*;
pub(crate) use file_node_search_commands::*;
pub use file_node_trash_commands::*;
pub(crate) use file_node_update_commands::*;
pub use file_session_commands::*;
pub(crate) use label_commands::*;
pub use polar_commands::*;
pub use session_commands::*;
pub use usage_billing_commands::*;
pub use user_commands::*;
pub(crate) use user_email_commands::*;
pub(crate) use user_insert_commands::*;
pub(crate) use user_password_commands::*;
pub(crate) use user_profile_commands::*;
pub use user_subscription_commands::*;

use crate::config::CACHE_CONFIG;

type ValidatorResult<T = ()> = Result<T, ValidationErrors>;

trait AsyncRedisCacheExt<K> {
    fn cache_delete(&self, prefix: &str, key: &K) -> impl Future<Output = ()> + Send;
}

impl<K, V> AsyncRedisCacheExt<K> for OnceCell<AsyncRedisCache<K, V>>
where
    K: Clone + Display + Send + Sync,
    V: DeserializeOwned + Send + Serialize,
{
    async fn cache_delete(&self, prefix: &str, key: &K) {
        let _ = self
            .get_or_init(|| async { redis_cache_store(prefix).await })
            .await
            .async_cache_delete(key)
            .await;
    }
}

trait OrSQLxError<T> {
    fn or_invalid_argument(self, name: &str) -> Result<T, sqlx::Error>;

    #[allow(dead_code)]
    fn or_row_not_found(self) -> Result<T, sqlx::Error>;
}

impl<T> OrSQLxError<T> for Option<T> {
    fn or_invalid_argument(self, name: &str) -> Result<T, sqlx::Error> {
        self.ok_or_else(|| sqlx::Error::InvalidArgument(name.to_owned()))
    }

    fn or_row_not_found(self) -> Result<T, sqlx::Error> {
        self.ok_or_else(|| sqlx::Error::RowNotFound)
    }
}

impl<T, E> OrSQLxError<T> for Result<T, E> {
    fn or_invalid_argument(self, name: &str) -> Result<T, sqlx::Error> {
        self.map_err(|_| sqlx::Error::InvalidArgument(name.to_owned()))
    }

    fn or_row_not_found(self) -> Result<T, sqlx::Error> {
        self.map_err(|_| sqlx::Error::RowNotFound)
    }
}

trait OrValidationErrors<T> {
    fn or_validation_errors(self) -> ValidatorResult<T>;

    #[allow(dead_code)]
    fn or_validation_errors_with(self, field: &'static str, error: ValidationError) -> ValidatorResult<T>;
}

impl<T> OrValidationErrors<T> for Option<T> {
    fn or_validation_errors(self) -> ValidatorResult<T> {
        self.ok_or_else(Default::default)
    }

    fn or_validation_errors_with(self, field: &'static str, error: ValidationError) -> ValidatorResult<T> {
        self.ok_or_else(|| ValidationErrors::with(field, error))
    }
}

impl<T, E> OrValidationErrors<T> for Result<T, E> {
    fn or_validation_errors(self) -> ValidatorResult<T> {
        self.map_err(|_| Default::default())
    }

    fn or_validation_errors_with(self, field: &'static str, error: ValidationError) -> ValidatorResult<T> {
        self.map_err(|_| ValidationErrors::with(field, error))
    }
}

trait ValidationErrorsExt {
    fn with(field: &'static str, error: ValidationError) -> ValidationErrors;
}

impl ValidationErrorsExt for ValidationErrors {
    fn with(field: &'static str, error: ValidationError) -> ValidationErrors {
        let mut validation_errors = ValidationErrors::new();

        validation_errors.add(field, error);

        validation_errors
    }
}

pub(crate) fn block_on<T>(f: impl Future<Output = T>) -> T {
    tokio::task::block_in_place(move || tokio::runtime::Handle::current().block_on(f))
}

fn encrypt_password(value: &str) -> String {
    let argon2 = Argon2::default();

    argon2.hash_password(value.as_bytes()).unwrap().to_string()
}

fn random_string<R: SampleRange<u8>>(length: R) -> String {
    let mut rng = rand::rng();

    let length = rng.random_range(length);

    rng.sample_iter(&Alphanumeric)
        .take(length as usize)
        .map(char::from)
        .collect()
}

pub(crate) fn random_numeric_string(length: u8) -> String {
    let mut rng = rand::rng();

    (0..length).map(|_| rng.random_range(0..=9).to_string()).collect()
}

async fn redis_cache_store<K, V>(prefix: &str) -> AsyncRedisCache<K, V>
where
    K: Display + Send + Sync,
    V: DeserializeOwned + Send + Serialize,
{
    AsyncRedisCache::builder(prefix)
        .ttl(CACHE_CONFIG.ttl())
        .connection_string(&CACHE_CONFIG.redis_url)
        .refresh_on_hit(true)
        .build()
        .await
        .expect("Could not get redis cache")
}

pub(crate) fn verify_password(encrypted_password: &str, password: &str) -> bool {
    let argon2 = Argon2::default();

    let Ok(password_hash) = PasswordHash::new(encrypted_password) else {
        return false;
    };

    argon2.verify_password(password.as_bytes(), &password_hash).is_ok()
}

#[cfg(test)]
mod tests {
    use crate::test_utils::fake_password;

    use super::*;

    #[test]
    fn random_numeric_string_with_valid_params_return_numeric_string() {
        let length = 10;

        let numeric_string = random_numeric_string(length);

        assert_eq!(numeric_string.len() as u8, length);
        assert!(numeric_string.chars().all(|c| c.is_numeric()));
    }

    #[test]
    fn random_string_with_valid_params_return_string() {
        let length = 5..=10;

        let random_string = random_string(length.clone());

        assert!(length.contains(&(random_string.len() as u8)));
        assert!(random_string.chars().all(|c| c.is_alphanumeric()));
    }

    #[test]
    fn verify_password_with_valid_params_return_true() {
        let password = fake_password();
        let encrypted_password = encrypt_password(&password);

        let is_valid = verify_password(&encrypted_password, &password);

        assert!(is_valid);
    }

    #[test]
    fn verify_password_with_invalid_params_return_false() {
        let password = fake_password();
        let encrypted_password = encrypt_password(&password);
        let wrong_password = fake_password();

        let is_valid = verify_password(&encrypted_password, &wrong_password);

        assert!(!is_valid);
    }
}
