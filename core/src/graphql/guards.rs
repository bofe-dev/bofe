use async_graphql::{Context, Guard, Result};

use super::context::ContextExt;

#[derive(Default)]
pub struct WriteFileGuard;

impl Guard for WriteFileGuard {
    async fn check(&self, ctx: &Context<'_>) -> Result<()> {
        if ctx.user_opt().is_some() || ctx.file_access_opt().map(|fa| fa.can_write).unwrap_or_default() {
            Ok(())
        } else {
            Err("Unauthorized".into())
        }
    }
}

#[derive(Default)]
pub struct GuestGuard;

impl Guard for GuestGuard {
    async fn check(&self, ctx: &Context<'_>) -> Result<()> {
        if ctx.user_opt().is_none() {
            Ok(())
        } else {
            Err("Forbidden".into())
        }
    }
}

#[derive(Default)]
pub struct UserGuard;

impl Guard for UserGuard {
    async fn check(&self, ctx: &Context<'_>) -> Result<()> {
        if ctx.user_opt().is_some() {
            Ok(())
        } else {
            Err("Unauthorized".into())
        }
    }
}
