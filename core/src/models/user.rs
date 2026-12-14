use std::borrow::Cow;

use bytesize::ByteSize;
use serde::{Deserialize, Serialize};
use time::{Date, OffsetDateTime};
use url::Url;
use uuid::Uuid;

use crate::commands;
use crate::config::{API_CONFIG, BILLING_CONFIG};
use crate::enums::{CountryCode, LanguageCode};
use crate::types::Money;

use super::Blob;

#[derive(Clone, Deserialize, Serialize)]
pub struct User<'a> {
    pub id: Uuid,
    pub username: Cow<'a, str>,
    pub email: Cow<'a, str>,
    pub email_verified_at: Option<OffsetDateTime>,
    #[serde(skip_serializing)]
    pub(crate) encrypted_password: Cow<'a, str>,
    pub full_name: Cow<'a, str>,
    pub display_name: Cow<'a, str>,
    pub birthdate: Date,
    pub language_code: LanguageCode,
    pub country_code: CountryCode,
    pub avatar_image_blob_id: Option<Uuid>,
    pub total_space_bytes: i64,
    pub free_quota_bytes: i64,
    pub polar_subscription_id: Option<Uuid>,
    pub polar_subscription_canceled_at: Option<OffsetDateTime>,
    pub polar_subscription_started_at: Option<OffsetDateTime>,
    pub polar_subscription_ends_at: Option<OffsetDateTime>,
    pub created_at: OffsetDateTime,
    pub updated_at: Option<OffsetDateTime>,
}

impl User<'_> {
    pub async fn avatar_image_blob(&self) -> sqlx::Result<Option<Blob<'_>>> {
        Ok(if let Some(blob_id) = self.avatar_image_blob_id {
            Some(commands::get_blob_by_id(blob_id).await?)
        } else {
            None
        })
    }

    pub fn avatar_image_url(&self) -> anyhow::Result<Option<Url>> {
        Ok(if self.avatar_image_blob_id.is_some() {
            Some(API_CONFIG.base_url.join(&format!("users/{}/avatar-image", self.id))?)
        } else {
            None
        })
    }

    pub fn avatar_image_thumbnail_url(&self, width: u16, height: u16) -> anyhow::Result<Option<Url>> {
        Ok(if self.avatar_image_blob_id.is_some() {
            Some(API_CONFIG.base_url.join(&format!(
                "users/{}/avatar-image/thumbnail?width={width}&height={height}",
                self.id
            ))?)
        } else {
            None
        })
    }

    pub(crate) fn email_is_verified(&self) -> bool {
        self.email_verified_at.is_some()
    }

    pub(crate) fn initials(&self) -> String {
        self.username[0..2].to_uppercase()
    }

    pub async fn available_space(&self) -> sqlx::Result<ByteSize> {
        self.used_space()
            .await
            .map(|used_space| self.total_space() - used_space)
    }

    pub async fn billable_used_space(&self) -> sqlx::Result<ByteSize> {
        let used_space = self.used_space().await?;
        let free_quota = self.free_quota();

        if used_space > free_quota {
            Ok(used_space - free_quota)
        } else {
            Ok(ByteSize(0))
        }
    }

    pub fn total_space(&self) -> ByteSize {
        if self.polar_subscription_is_active() && !self.polar_subscription_is_canceled() {
            ByteSize(self.total_space_bytes as u64).max(self.free_quota())
        } else {
            self.free_quota()
        }
    }

    pub async fn used_space(&self) -> sqlx::Result<ByteSize> {
        commands::get_user_used_space(self).await
    }

    pub fn free_quota(&self) -> ByteSize {
        ByteSize(self.free_quota_bytes as u64).max(BILLING_CONFIG.free_quota)
    }

    pub async fn min_quota(&self) -> sqlx::Result<ByteSize> {
        Ok(ByteSize::gib(
            self.free_quota().max(self.used_space().await?).as_gib().floor() as u64 + 1,
        ))
    }

    pub fn max_quota(&self) -> ByteSize {
        BILLING_CONFIG.max_quota
    }

    pub fn price_byte_hour(&self) -> Money {
        BILLING_CONFIG.price_byte_hour.clone()
    }

    pub(crate) fn polar_subscription_is_active(&self) -> bool {
        self.polar_subscription_started_at.is_some()
            && self
                .polar_subscription_ends_at
                .map_or_else(|| true, |ends_at| ends_at > OffsetDateTime::now_utc())
    }

    pub async fn polar_subscription_is_cancelable(&self) -> sqlx::Result<bool> {
        Ok(self.free_quota() >= self.used_space().await?)
    }

    pub(crate) fn polar_subscription_is_canceled(&self) -> bool {
        self.polar_subscription_canceled_at.is_some()
    }

    pub(crate) fn verify_password(&self, password: &str) -> bool {
        commands::verify_password(&self.encrypted_password, password)
    }
}
