use async_graphql::{Context, Object};

use crate::Info;
use crate::graphql::context::ContextExt;
use crate::graphql::objects::{ApplicationObject, InfoObject};

pub struct QueryRoot;

#[Object]
impl QueryRoot {
    async fn current_application<'a>(&self, ctx: &'a Context<'_>) -> ApplicationObject<'a> {
        ApplicationObject(ctx.application().clone())
    }

    async fn info(&self) -> InfoObject {
        InfoObject(Info::default())
    }
}
