use std::ops::RangeInclusive;
use std::path::PathBuf;
use std::sync::LazyLock;
use std::time::Duration;

use bytesize::ByteSize;
use envconfig::Envconfig;
use url::Url;

pub(crate) static API_CONFIG: LazyLock<ApiConfig> = LazyLock::new(|| ApiConfig::init_from_env().unwrap());
pub(crate) static APPLICATION_CONFIG: LazyLock<ApplicationConfig> =
    LazyLock::new(|| ApplicationConfig::init_from_env().unwrap());
pub(crate) static BILLING_CONFIG: LazyLock<BillingConfig> = LazyLock::new(|| BillingConfig::init_from_env().unwrap());
pub(crate) static BLOB_CONFIG: LazyLock<BlobConfig> = LazyLock::new(|| BlobConfig::init_from_env().unwrap());
pub(crate) static CACHE_CONFIG: LazyLock<CacheConfig> = LazyLock::new(|| CacheConfig::init_from_env().unwrap());
pub(crate) static CONFIRMATION_CONFIG: LazyLock<ConfirmationConfig> =
    LazyLock::new(|| ConfirmationConfig::init_from_env().unwrap());
pub(crate) static DATABASE_CONFIG: LazyLock<DatabaseConfig> =
    LazyLock::new(|| DatabaseConfig::init_from_env().unwrap());
pub(crate) static FILE_CONFIG: LazyLock<FileConfig> = LazyLock::new(|| FileConfig::init_from_env().unwrap());
pub(crate) static MONITOR_CONFIG: LazyLock<MonitorConfig> = LazyLock::new(|| MonitorConfig::init_from_env().unwrap());
#[allow(dead_code)]
pub(crate) static POLAR_CONFIG: LazyLock<PolarConfig> = LazyLock::new(|| PolarConfig::init_from_env().unwrap());
pub(crate) static SESSION_CONFIG: LazyLock<SessionConfig> = LazyLock::new(|| SessionConfig::init_from_env().unwrap());

#[derive(Envconfig)]
pub struct ApiConfig {
    #[envconfig(from = "API_BASE_URL", default = "http://127.0.0.1:8000/")]
    pub base_url: Url,
}

#[derive(Envconfig)]
pub(crate) struct ApplicationConfig {
    #[envconfig(from = "APPLICATION_JWE_TTL_SECS", default = "3600")]
    pub jwe_ttl_secs: u64,
    #[envconfig(from = "APPLICATION_JWT_TTL_SECS", default = "3600")]
    pub jwt_ttl_secs: u64,
}

#[derive(Envconfig)]
pub(crate) struct BillingConfig {
    #[envconfig(from = "BILLING_FREE_QUOTA_BYTES", default = "1073741824")]
    pub free_quota_bytes: u64,
    #[envconfig(from = "BILLING_MAX_QUOTA_BYTES", default = "107374182400")]
    pub max_quota_bytes: u64,
    #[allow(dead_code)]
    #[envconfig(from = "BILLING_PRICE_BYTE_HOUR", default = "0.000000000000013")]
    pub price_byte_hour: f64,
}

impl BillingConfig {
    pub fn free_quota(&self) -> ByteSize {
        ByteSize(self.free_quota_bytes)
    }

    #[allow(dead_code)]
    pub fn max_quota(&self) -> ByteSize {
        ByteSize(self.max_quota_bytes)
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
    #[envconfig(from = "FILE_APPLICATION_JWE_TTL_SECS", default = "3600")]
    pub file_application_jwe_ttl_secs: u64,
    #[envconfig(from = "FILE_APPLICATION_JWT_TTL_SECS", default = "3600")]
    pub file_application_jwt_ttl_secs: u64,
    #[envconfig(from = "FILE_SESSION_TOKEN_MIN_LENGTH", default = "32")]
    session_token_min_length: u8,
    #[envconfig(from = "FILE_SESSION_TOKEN_MAX_LENGTH", default = "64")]
    session_token_max_length: u8,
    #[envconfig(from = "FILE_SESSION_TTL_SECS", default = "3600")]
    session_ttl_secs: u64,
}

impl FileConfig {
    pub fn session_token_length(&self) -> RangeInclusive<u8> {
        self.session_token_min_length..=self.session_token_max_length
    }

    pub fn session_ttl(&self) -> Duration {
        Duration::from_secs(self.session_ttl_secs)
    }
}

#[derive(Envconfig)]
pub(crate) struct MonitorConfig {
    #[envconfig(from = "MONITOR_REDIS_URL", default = "redis://127.0.0.1:6379/1")]
    pub redis_url: String,
}

#[allow(dead_code)]
#[derive(Envconfig)]
pub(crate) struct PolarConfig {
    #[envconfig(from = "POLAR_ACCESS_TOKEN", default = "")]
    pub access_token: String,
    #[envconfig(from = "POLAR_BASE_URL", default = "https://sandbox-api.polar.sh/v1/")]
    pub base_url: String,
    #[envconfig(from = "POLAR_SUBSCRIPTION_ID", default = "")]
    pub subscription_id: String,
    #[envconfig(from = "POLAR_SUCCESS_BASE_URL", default = "http://127.0.0.1:8080/")]
    pub success_base_url: String,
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
