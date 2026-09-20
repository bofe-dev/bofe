use async_graphql::{Context, Object, Result};

use crate::graphql::objects::FileNodeObject;
use crate::{Info, commands};

use super::context::ContextExt;
use super::guards::UserGuard;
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

    #[graphql(guard = "UserGuard")]
    async fn trashed_file_nodes(&self, ctx: &Context<'_>) -> Result<Vec<FileNodeObject<'_>>> {
        let user = ctx.user();

        Ok(commands::get_trashed_file_nodes(user)
            .await?
            .into_iter()
            .map(FileNodeObject)
            .collect())
    }
}
