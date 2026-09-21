use std::borrow::Cow;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::enums::ApplicationScope;

#[derive(Clone, Deserialize, Serialize)]
pub struct Application<'a> {
    pub id: Uuid,
    pub name: Cow<'a, str>,
    pub(crate) token: Cow<'a, str>,
    pub scopes: Vec<ApplicationScope>,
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

    pub fn has_all_scopes(&self) -> bool {
        self.scopes.contains(&ApplicationScope::All)
    }

    pub fn has_any_scopes(&self, scopes: &[ApplicationScope]) -> bool {
        self.scopes.iter().any(|scope| scopes.contains(scope))
    }

    pub fn has_files_scopes(&self) -> bool {
        self.has_any_scopes(&[ApplicationScope::All, ApplicationScope::WriteFile])
    }

    pub fn has_scope(&self, scope: ApplicationScope) -> bool {
        self.scopes.contains(&scope)
    }
}
