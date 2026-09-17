use std::borrow::Cow;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

mod blob;
mod confirmation;
mod file_access;
mod file_node;
mod session;
mod user;

pub use blob::Blob;
pub use confirmation::Confirmation;
pub use file_access::FileAccess;
pub use file_node::FileNode;
pub use session::Session;
pub use user::User;

#[derive(Clone, Deserialize, Serialize)]
pub struct Application<'a> {
    pub id: Uuid,
    pub name: Cow<'a, str>,
    pub(crate) token: Cow<'a, str>,
    pub expires_at: DateTime<Utc>,
    pub deprecated_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
}

impl Application<'_> {
    pub(crate) fn is_deprecated(&self) -> bool {
        self.deprecated_at.is_some()
    }

    pub fn full_token(&self) -> String {
        format!("{}:{}", self.id, self.token)
    }
}
