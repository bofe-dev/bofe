mod config;
mod constants;
mod pagination;
mod types;

#[cfg(test)]
mod test_utils;

pub mod commands;
pub mod enums;
pub mod graphql;
pub mod jobs;
pub mod locales;
pub mod models;
pub mod params;
pub mod tracing;

use std::sync::LazyLock;

use serde::Serialize;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use time::OffsetDateTime;
use tokio::sync::OnceCell;

use crate::config::DATABASE_CONFIG;
use crate::jobs::JobsStorage;

pub static INFO: LazyLock<Info> = LazyLock::new(Info::default);

#[derive(Clone, Serialize)]
pub struct Info {
    #[serde(with = "time::serde::rfc3339")]
    pub built_at: OffsetDateTime,
    pub version: String,
    pub environment: String,
}

impl Default for Info {
    fn default() -> Self {
        let build_timestamp = env!("BUILD_TIMESTAMP")
            .parse::<i128>()
            .expect("Could not parse build timestamp");

        Self {
            built_at: OffsetDateTime::from_unix_timestamp_nanos(build_timestamp)
                .expect("Could not create build datetime"),
            version: env!("CARGO_PKG_VERSION").to_string(),
            environment: if cfg!(debug_assertions) {
                "development".to_owned()
            } else {
                "production".to_owned()
            },
        }
    }
}

static DB_POOL_CELL: OnceCell<PgPool> = OnceCell::const_new();
static JOBS_STORAGE_CELL: OnceCell<JobsStorage> = OnceCell::const_new();

async fn db_pool<'a>() -> &'a PgPool {
    DB_POOL_CELL
        .get_or_init(|| async {
            PgPoolOptions::new()
                .max_connections(DATABASE_CONFIG.max_connections)
                .connect(&DATABASE_CONFIG.url)
                .await
                .expect("Could not create DB pool.")
        })
        .await
}

pub async fn jobs_storage<'a>() -> &'a JobsStorage {
    JOBS_STORAGE_CELL
        .get_or_init(|| async { JobsStorage::new().await })
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn info_default_returns_build_datetime() {
        let info = Info::default();
        let now = OffsetDateTime::now_utc();

        assert!(info.built_at <= now);
    }
}
