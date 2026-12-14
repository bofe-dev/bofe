use std::borrow::Cow;

use time::OffsetDateTime;
use uuid::Uuid;

use crate::commands;
use crate::enums::ConfirmationAction;
use crate::models::User;

#[derive(Clone)]
pub struct Confirmation<'a> {
    pub id: Uuid,
    pub user_id: Uuid,
    pub action: ConfirmationAction,
    pub(crate) encrypted_code: Cow<'a, str>,
    pub pending_attempts: i16,
    pub created_at: OffsetDateTime,
    pub updated_at: Option<OffsetDateTime>,
}

impl Confirmation<'_> {
    pub async fn user(&self) -> sqlx::Result<User<'_>> {
        commands::get_user_by_id(self.user_id).await
    }

    pub fn verify_code(&self, code: &str) -> bool {
        commands::verify_password(&self.encrypted_code, code)
    }
}
