use std::borrow::Cow;

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::types::ColorCode;

#[derive(Deserialize, Serialize)]
pub struct Label<'a> {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: Cow<'a, str>,
    pub(crate) color_code: ColorCode,
    pub created_at: OffsetDateTime,
    pub updated_at: Option<OffsetDateTime>,
}
