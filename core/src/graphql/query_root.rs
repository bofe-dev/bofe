use async_graphql::connection::{Connection, Edge, EmptyFields, query};
use async_graphql::{Context, Object, Result};
use uuid::Uuid;

use crate::graphql::objects::{
    FavoriteObject, FileApplicationObject, FileNodeObject, LabelObject, PolarCheckoutSessionObject,
};
use crate::pagination::PageParams;
use crate::{INFO, commands};

use super::context::ContextExt;
use super::guards::UserGuard;
use super::objects::{InfoObject, UserObject};
pub struct QueryRoot;

#[Object]
impl QueryRoot {
    async fn current_user<'a>(&self, ctx: &'a Context<'_>) -> Option<UserObject<'a>> {
        ctx.user_opt().map(|user| UserObject(user.clone()))
    }

    async fn info(&self) -> InfoObject {
        InfoObject(INFO.clone())
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn favorites(&self, ctx: &Context<'_>) -> Result<Vec<FavoriteObject>> {
        let user = ctx.user();

        Ok(commands::get_favorites(user)
            .await?
            .into_iter()
            .map(FavoriteObject)
            .collect())
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn labels(&self, ctx: &Context<'_>) -> Result<Vec<LabelObject<'_>>> {
        let user = ctx.user();

        Ok(commands::get_labels(user).await?.into_iter().map(LabelObject).collect())
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn file_applications(
        &self,
        can_create: Option<bool>,
        can_update: Option<bool>,
    ) -> Result<Vec<FileApplicationObject<'_>>> {
        Ok(commands::get_file_applications(None, can_create, can_update)
            .await?
            .into_iter()
            .map(FileApplicationObject)
            .collect())
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn file_nodes(&self, ctx: &Context<'_>, parent_id: Option<Uuid>) -> Result<Vec<FileNodeObject<'_>>> {
        let user = ctx.user();

        let parent = if let Some(id) = parent_id {
            Some(&commands::get_folder_by_id(id).await?.with_user(user)?)
        } else {
            None
        };

        Ok(commands::get_file_nodes(user, parent)
            .await?
            .into_iter()
            .map(FileNodeObject)
            .collect())
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn file_nodes_connection(
        &self,
        ctx: &Context<'_>,
        after: Option<String>,
        first: Option<i32>,
        parent_id: Option<Uuid>,
    ) -> Result<Connection<Uuid, FileNodeObject<'_>, EmptyFields, EmptyFields>> {
        query(after, None, first, None, |after, _before, first, _last| async move {
            let user = ctx.user();

            let parent = if let Some(id) = parent_id {
                Some(&commands::get_folder_by_id(id).await?.with_user(user)?)
            } else {
                None
            };

            let cursor_page = commands::paginate_file_nodes(PageParams::new(after, first), user, parent).await?;

            let mut connection = Connection::new(false, cursor_page.has_next_page);

            connection.edges.extend(
                cursor_page
                    .nodes
                    .into_iter()
                    .map(|file_node| Edge::new(file_node.id, FileNodeObject(file_node))),
            );

            Ok::<_, async_graphql::Error>(connection)
        })
        .await
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn file_node(&self, ctx: &Context<'_>, id: Uuid) -> Result<FileNodeObject<'_>> {
        let user = ctx.user();

        Ok(commands::get_file_node_by_id(id)
            .await?
            .with_user(user)
            .map(FileNodeObject)?)
    }

    async fn polar_checkout_session(&self, id: Uuid) -> Result<PolarCheckoutSessionObject> {
        Ok(commands::get_polar_checkout_session(id)
            .await
            .map(PolarCheckoutSessionObject)?)
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn search_file_nodes(&self, ctx: &Context<'_>, query: String) -> Result<Vec<FileNodeObject<'_>>> {
        let user = ctx.user();

        Ok(commands::get_file_nodes_search(user, &query)
            .await?
            .into_iter()
            .map(FileNodeObject)
            .collect())
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn search_file_nodes_connection(
        &self,
        ctx: &Context<'_>,
        after: Option<String>,
        first: Option<i32>,
        #[graphql(name = "query")] q: String,
    ) -> Result<Connection<Uuid, FileNodeObject<'_>, EmptyFields, EmptyFields>> {
        query(after, None, first, None, |after, _before, first, _last| async move {
            let user = ctx.user();

            let cursor_page = commands::paginate_file_nodes_search(PageParams::new(after, first), user, &q).await?;

            let mut connection = Connection::new(false, cursor_page.has_next_page);

            connection.edges.extend(
                cursor_page
                    .nodes
                    .into_iter()
                    .map(|file_node| Edge::new(file_node.id, FileNodeObject(file_node))),
            );

            Ok::<_, async_graphql::Error>(connection)
        })
        .await
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn trashed_file_nodes(&self, ctx: &Context<'_>) -> Result<Vec<FileNodeObject<'_>>> {
        let user = ctx.user();

        Ok(commands::get_trashed_file_nodes(user)
            .await?
            .into_iter()
            .map(FileNodeObject)
            .collect())
    }

    async fn user_by_username<'a>(&self, username: String) -> Result<UserObject<'a>> {
        Ok(commands::get_user_by_username(&username).await.map(UserObject)?)
    }
}
