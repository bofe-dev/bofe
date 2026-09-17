use std::ops::RangeInclusive;
use std::path::PathBuf;
use std::sync::LazyLock;
use std::time::Duration;

use bytesize::ByteSize;
use envconfig::Envconfig;
use url::Url;

pub(crate) static APPLICATION_CONFIG: LazyLock<ApplicationConfig> =
    LazyLock::new(|| ApplicationConfig::init_from_env().unwrap());
pub(crate) static CACHE_CONFIG: LazyLock<CacheConfig> = LazyLock::new(|| CacheConfig::init_from_env().unwrap());
pub(crate) static CONFIRMATION_CONFIG: LazyLock<ConfirmationConfig> =
    LazyLock::new(|| ConfirmationConfig::init_from_env().unwrap());
pub(crate) static DATABASE_CONFIG: LazyLock<DatabaseConfig> =
    LazyLock::new(|| DatabaseConfig::init_from_env().unwrap());
pub(crate) static FILE_CONFIG: LazyLock<FileConfig> = LazyLock::new(|| FileConfig::init_from_env().unwrap());
pub(crate) static MONITOR_CONFIG: LazyLock<MonitorConfig> = LazyLock::new(|| MonitorConfig::init_from_env().unwrap());
pub(crate) static SESSION_CONFIG: LazyLock<SessionConfig> = LazyLock::new(|| SessionConfig::init_from_env().unwrap());
pub(crate) static BLOB_CONFIG: LazyLock<BlobConfig> = LazyLock::new(|| BlobConfig::init_from_env().unwrap());

#[derive(Envconfig)]
pub(crate) struct ApplicationConfig {
    #[envconfig(from = "APPLICATION_TOKEN_MIN_LENGTH", default = "64")]
    token_min_length: u8,
    #[envconfig(from = "APPLICATION_TOKEN_MAX_LENGTH", default = "128")]
    token_max_length: u8,
    #[envconfig(from = "APPLICATION_TTL_SECS", default = "31104000")]
    ttl_secs: u64,
}

impl ApplicationConfig {
    pub fn token_length(&self) -> RangeInclusive<u8> {
        self.token_min_length..=self.token_max_length
    }

    pub fn ttl(&self) -> Duration {
        Duration::from_secs(self.ttl_secs)
    }
}

#[derive(Envconfig)]
pub(crate) struct BlobConfig {
    #[envconfig(from = "BLOB_MAX_SIZE_BYTES", default = "104857600")]
    pub max_size_bytes: u64,
    #[envconfig(from = "BLOB_BASE_PATH", default = "./storage/blobs/")]
    pub base_path: PathBuf,
}

impl BlobConfig {
    pub fn max_file_size(&self) -> ByteSize {
        ByteSize(self.max_size_bytes)
    }
}

#[derive(Envconfig)]
pub(crate) struct CacheConfig {
    #[envconfig(from = "CACHE_REDIS_URL", default = "redis://127.0.0.1:6379/0")]
    pub redis_url: String,
    #[envconfig(from = "CACHE_TTL_SECS", default = "3600")]
    ttl_secs: u64,
}

impl CacheConfig {
    pub fn ttl(&self) -> Duration {
        Duration::from_secs(self.ttl_secs)
    }
}

#[derive(Envconfig)]
pub(crate) struct ConfirmationConfig {
    #[envconfig(from = "CONFIRMATION_CODE_LENGTH", default = "6")]
    pub code_length: u8,
}

#[derive(Envconfig)]
pub(crate) struct DatabaseConfig {
    #[envconfig(from = "DATABASE_MAX_CONNECTIONS", default = "5")]
    pub max_connections: u32,
    #[envconfig(from = "DATABASE_URL", default = "postgres://bofe:bofe@127.0.0.1:5432/bofe_dev")]
    pub url: String,
}

#[derive(Envconfig)]
pub(crate) struct FileConfig {
    #[envconfig(from = "FILE_ACCESS_TOKEN_MIN_LENGTH", default = "32")]
    access_token_min_length: u8,
    #[envconfig(from = "FILE_ACCESS_TOKEN_MAX_LENGTH", default = "64")]
    access_token_max_length: u8,
    #[envconfig(from = "FILE_ACCESS_TTL_SECS", default = "3600")]
    access_ttl_secs: u64,
    #[envconfig(from = "FILE_BASE_URL", default = "http://127.0.0.1:8000/files/")]
    pub base_url: Url,
}

impl FileConfig {
    pub fn access_token_length(&self) -> RangeInclusive<u8> {
        self.access_token_min_length..=self.access_token_max_length
    }

    pub fn access_ttl(&self) -> Duration {
        Duration::from_secs(self.access_ttl_secs)
    }
}

#[derive(Envconfig)]
pub(crate) struct MonitorConfig {
    #[envconfig(from = "MONITOR_REDIS_URL", default = "redis://127.0.0.1:6379/2")]
    pub redis_url: String,
}

#[derive(Envconfig)]
pub(crate) struct SessionConfig {
    #[envconfig(from = "SESSION_TOKEN_MIN_LENGTH", default = "64")]
    token_min_length: u8,
    #[envconfig(from = "SESSION_TOKEN_MAX_LENGTH", default = "128")]
    token_max_length: u8,
    #[envconfig(from = "SESSION_TTL_SECS", default = "2592000")]
    ttl_secs: u64,
}

impl SessionConfig {
    pub fn token_length(&self) -> RangeInclusive<u8> {
        self.token_min_length..=self.token_max_length
    }

    pub fn ttl(&self) -> Duration {
        Duration::from_secs(self.ttl_secs)
    }
}
