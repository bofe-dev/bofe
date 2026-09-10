use async_graphql::{Context, Object};

use crate::Info;

use super::context::ContextExt;
use super::objects::{ApplicationObject, InfoObject, UserObject};

pub struct QueryRoot;

#[Object]
impl QueryRoot {
    async fn current_application<'a>(&self, ctx: &'a Context<'_>) -> ApplicationObject<'a> {
        ApplicationObject(ctx.application().clone())
    }

    async fn current_user<'a>(&self, ctx: &'a Context<'_>) -> Option<UserObject<'a>> {
        ctx.user_opt().map(|user| UserObject(user.clone()))
    }

    async fn info(&self) -> InfoObject {
        InfoObject(Info::default())
    }
}
