use async_graphql::{Context, Guard, Result};
use uuid::Uuid;

use crate::models::User;

use super::context::ContextExt;

#[derive(Default)]
pub struct GuestGuard;

impl Guard for GuestGuard {
    async fn check(&self, ctx: &Context<'_>) -> Result<()> {
        if ctx.application_opt().is_some() && ctx.user_opt().is_none() {
            Ok(())
        } else {
            Err("Forbidden".into())
        }
    }
}

#[derive(Default)]
pub struct UserGuard {
    pub user_id: Option<Uuid>,
}

impl UserGuard {
    pub fn new(user: Option<&User<'_>>) -> Self {
        Self {
            user_id: user.map(|u| u.id),
        }
    }
}

impl Guard for UserGuard {
    async fn check(&self, ctx: &Context<'_>) -> Result<()> {
        if let Some(user) = ctx.user_opt()
            && self.user_id.is_none_or(|id| user.id == id)
        {
            Ok(())
        } else {
            Err("Unauthorized".into())
        }
    }
}
