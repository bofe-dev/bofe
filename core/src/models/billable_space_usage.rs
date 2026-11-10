use bytesize::ByteSize;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Deserialize, Serialize)]
pub struct BillableSpaceUsage {
    pub id: Uuid,
    pub user_id: Uuid,
    pub size_bytes: i64,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
}

impl BillableSpaceUsage {
    pub fn size(&self) -> ByteSize {
        ByteSize(self.size_bytes as u64)
    }
}
