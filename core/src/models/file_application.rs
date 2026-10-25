use std::borrow::Cow;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use chrono::{DateTime, Utc};
use jwt_simple::prelude::{A256KWKey, Claims, Duration, HS256Key, JWTClaims, MACLike};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use url::Url;
use uuid::Uuid;

use crate::config::FILE_CONFIG;
use crate::enums::BlobFileType;
use crate::params::FileApplicationAcceptedFileParams;

#[derive(Clone, Deserialize, PartialEq, Serialize)]
pub struct FileApplicationAcceptedFile<'a> {
    pub file_type: BlobFileType,
    pub extensions: Cow<'a, [String]>,
}

pub type FileApplicationAcceptedFiles<'a> = Json<Vec<FileApplicationAcceptedFile<'a>>>;

impl From<&FileApplicationAcceptedFileParams> for FileApplicationAcceptedFile<'_> {
    fn from(value: &FileApplicationAcceptedFileParams) -> Self {
        FileApplicationAcceptedFile {
            file_type: value.file_type,
            extensions: Cow::Owned(value.extensions.clone()),
        }
    }
}

#[derive(Clone, Deserialize, Serialize)]
pub struct FileApplication<'a> {
    pub id: Uuid,
    pub name: Cow<'a, str>,
    pub url: Cow<'a, str>,
    pub accepted_files: FileApplicationAcceptedFiles<'a>,
    pub can_create: bool,
    pub can_update: bool,
    #[serde(skip_serializing)]
    pub(crate) jwe_secret: Cow<'a, [u8]>,
    #[serde(skip_serializing)]
    pub(crate) jwt_secret: Cow<'a, [u8]>,
    pub deprecated_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
}

impl FileApplication<'_> {
    pub fn url(&self) -> Url {
        Url::parse(&self.url).expect("Invalid URL")
    }

    pub fn is_deprecated(&self) -> bool {
        self.deprecated_at.is_some()
    }

    fn jwe_key(&self) -> Result<A256KWKey, jwt_simple::Error> {
        A256KWKey::from_bytes(&self.jwe_secret).map(|key| key.with_key_id(self.id))
    }

    pub fn jwe_secret_base64(&self) -> String {
        STANDARD.encode(&self.jwe_secret)
    }

    pub(crate) fn jwe_decrypt<T>(&self, token: &str) -> Result<JWTClaims<T>, jwt_simple::Error>
    where
        T: DeserializeOwned,
    {
        self.jwe_key()?.decrypt_token::<T>(token, None)
    }

    pub(crate) fn jwe_encrypt<T>(&self, data: T) -> Result<String, jwt_simple::Error>
    where
        T: Serialize,
    {
        let claims = Claims::with_custom_claims(data, Duration::from_secs(FILE_CONFIG.file_application_jwe_ttl_secs));

        self.jwe_key()?.encrypt(claims)
    }

    fn jwt_key(&self) -> HS256Key {
        HS256Key::from_bytes(&self.jwt_secret).with_key_id(&self.id.to_string())
    }

    pub fn jwt_secret_base64(&self) -> String {
        STANDARD.encode(&self.jwt_secret)
    }

    #[allow(dead_code)]
    pub(crate) fn jwt_authenticate<T>(&self, data: T) -> Result<String, jwt_simple::Error>
    where
        T: Serialize,
    {
        let claims = Claims::with_custom_claims(data, Duration::from_secs(FILE_CONFIG.file_application_jwt_ttl_secs));

        self.jwt_key().authenticate(claims)
    }

    pub(crate) fn jwt_verify<T>(&self, token: &str) -> Result<JWTClaims<T>, jwt_simple::Error>
    where
        T: DeserializeOwned,
    {
        self.jwt_key().verify_token::<T>(token, None)
    }
}
