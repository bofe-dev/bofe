use std::fmt::Display;

use cached::async_sync::OnceCell;
use cached::{AsyncRedisCache, ConcurrentCachedAsync};
use rand::RngExt;
use rand::distr::Alphanumeric;
use rand::distr::uniform::SampleRange;
use serde::Serialize;
use serde::de::DeserializeOwned;
use validator::{ValidationError, ValidationErrors};

mod application_commands;

pub use application_commands::*;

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

fn random_string<R: SampleRange<u8>>(length: R) -> String {
    let mut rng = rand::rng();

    let length = rng.random_range(length);

    rng.sample_iter(&Alphanumeric)
        .take(length as usize)
        .map(char::from)
        .collect()
}

async fn redis_cache_store<K, V>(prefix: &str) -> AsyncRedisCache<K, V>
where
    K: Display + Send + Sync,
    V: DeserializeOwned + Send + Serialize,
{
    AsyncRedisCache::builder(format!("{prefix}:"))
        .ttl(CACHE_CONFIG.ttl())
        .connection_string(&CACHE_CONFIG.redis_url)
        .refresh_on_hit(true)
        .build()
        .await
        .expect("Could not get redis cache")
}
