use bytesize::ByteSize;
use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::commands;
use crate::config::{BILLING_CONFIG, POLAR_CONFIG};
use crate::models::User;

#[derive(Clone, Deserialize, Serialize)]
pub struct UsageBilling {
    pub id: Uuid,
    pub user_id: Uuid,
    pub size_bytes: i64,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub notified_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
}

impl UsageBilling {
    pub fn size(&self) -> ByteSize {
        ByteSize(self.size_bytes as u64)
    }

    pub async fn user(&self) -> sqlx::Result<User<'_>> {
        commands::get_user_by_id(self.user_id).await
    }

    fn time_delta(&self) -> TimeDelta {
        self.finished_at.unwrap_or(Utc::now()) - self.started_at
    }

    fn num_hours(&self) -> f64 {
        self.time_delta().as_seconds_f64() / 3600.0
    }

    pub fn units(&self) -> f64 {
        (BILLING_CONFIG.price_byte_hour.clone() * self.num_hours() * self.size_bytes as f64).amount()
            / POLAR_CONFIG.price_unit.clone().amount()
    }
}
