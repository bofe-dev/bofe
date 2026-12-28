use async_graphql::connection::{Connection, Edge, EmptyFields, query};
use async_graphql::{Context, ID, Object, Result};
use time::{Date, OffsetDateTime};
use url::Url;
use uuid::Uuid;

use crate::commands;
use crate::enums::{CountryCode, LanguageCode};
use crate::graphql::ByteSizeScalar;
use crate::graphql::context::ContextExt;
use crate::graphql::guards::UserGuard;
use crate::models::User;
use crate::pagination::PageParams;
use crate::types::Money;

use super::FileNodeObject;

pub struct UserObject<'a>(pub User<'a>);

#[Object]
impl UserObject<'_> {
    async fn id(&self) -> ID {
        self.0.id.into()
    }

    async fn username(&self) -> &str {
        &self.0.username
    }

    #[graphql(guard = "UserGuard::new(Some(&self.0))")]
    async fn email(&self) -> &str {
        &self.0.email
    }

    #[graphql(guard = "UserGuard::new(Some(&self.0))")]
    async fn email_is_verified(&self) -> bool {
        self.0.email_is_verified()
    }

    async fn initials(&self) -> String {
        self.0.initials()
    }

    #[graphql(guard = "UserGuard::new(Some(&self.0))")]
    async fn available_space(&self) -> Result<ByteSizeScalar> {
        Ok(self.0.available_space().await?.into())
    }

    #[graphql(guard = "UserGuard::new(Some(&self.0))")]
    async fn total_space(&self) -> ByteSizeScalar {
        self.0.total_space().into()
    }

    #[graphql(guard = "UserGuard::new(Some(&self.0))")]
    async fn used_space(&self) -> Result<ByteSizeScalar> {
        Ok(self.0.used_space().await?.into())
    }

    #[graphql(guard = "UserGuard::new(Some(&self.0))")]
    async fn free_quota(&self) -> ByteSizeScalar {
        self.0.free_quota().into()
    }

    #[graphql(guard = "UserGuard::new(Some(&self.0))")]
    async fn min_quota(&self) -> Result<ByteSizeScalar> {
        Ok(self.0.min_quota().await?.into())
    }

    #[graphql(guard = "UserGuard::new(Some(&self.0))")]
    async fn max_quota(&self) -> ByteSizeScalar {
        self.0.max_quota().into()
    }

    #[graphql(guard = "UserGuard::new(Some(&self.0))")]
    async fn price_byte_hour(&self) -> Money {
        self.0.price_byte_hour()
    }

    #[graphql(guard = "UserGuard::new(Some(&self.0))")]
    async fn polar_subscription_is_active(&self) -> bool {
        self.0.polar_subscription_is_active()
    }

    #[graphql(guard = "UserGuard::new(Some(&self.0))")]
    async fn polar_subscription_is_cancelable(&self) -> Result<bool> {
        Ok(self.0.polar_subscription_is_cancelable().await?)
    }

    #[graphql(guard = "UserGuard::new(Some(&self.0))")]
    async fn polar_subscription_is_canceled(&self) -> bool {
        self.0.polar_subscription_is_canceled()
    }

    #[graphql(guard = "UserGuard::new(Some(&self.0))")]
    async fn polar_subscription_canceled_at(&self) -> Option<OffsetDateTime> {
        self.0.polar_subscription_canceled_at
    }

    #[graphql(guard = "UserGuard::new(Some(&self.0))")]
    async fn polar_subscription_started_at(&self) -> Option<OffsetDateTime> {
        self.0.polar_subscription_started_at
    }

    #[graphql(guard = "UserGuard::new(Some(&self.0))")]
    async fn polar_subscription_ends_at(&self) -> Option<OffsetDateTime> {
        self.0.polar_subscription_ends_at
    }

    async fn avatar_image_url(&self) -> Result<Option<Url>> {
        Ok(self.0.avatar_image_url()?)
    }

    async fn avatar_image_thumbnail_url(
        &self,
        #[graphql(default = 256)] width: u16,
        #[graphql(default = 256)] height: u16,
    ) -> Result<Option<Url>> {
        Ok(self.0.avatar_image_thumbnail_url(width, height)?)
    }

    async fn display_name(&self) -> &str {
        &self.0.display_name
    }

    async fn full_name(&self) -> &str {
        &self.0.full_name
    }

    async fn birthdate(&self) -> Date {
        self.0.birthdate
    }

    async fn language_code(&self) -> LanguageCode {
        self.0.language_code
    }

    async fn country_code(&self) -> CountryCode {
        self.0.country_code
    }

    async fn file_nodes(
        &self,
        ctx: &Context<'_>,
        parent_id: Option<Uuid>,
        #[graphql(default = false)] skip_private: bool,
    ) -> Result<Vec<FileNodeObject<'_>>> {
        let target_user = ctx.user_opt();

        let parent = if let Some(id) = parent_id {
            Some(
                &commands::get_folder_by_id(id)
                    .await?
                    .with_user(&self.0)?
                    .with_visibility_to(target_user)?,
            )
        } else {
            None
        };

        Ok(
            commands::get_file_nodes_for_target_user(&self.0, parent, target_user, skip_private)
                .await?
                .into_iter()
                .map(FileNodeObject)
                .collect(),
        )
    }

    async fn file_nodes_connection(
        &self,
        ctx: &Context<'_>,
        after: Option<String>,
        first: Option<i32>,
        parent_id: Option<Uuid>,
        #[graphql(default = false)] skip_private: bool,
    ) -> Result<Connection<Uuid, FileNodeObject<'_>, EmptyFields, EmptyFields>> {
        query(after, None, first, None, |after, _before, first, _last| async move {
            let target_user = ctx.user_opt();

            let parent = if let Some(id) = parent_id {
                Some(
                    &commands::get_folder_by_id(id)
                        .await?
                        .with_user(&self.0)?
                        .with_visibility_to(target_user)?,
                )
            } else {
                None
            };

            let cursor_page = commands::paginate_file_nodes_for_target_user(
                PageParams::new(after, first),
                &self.0,
                parent,
                target_user,
                skip_private,
            )
            .await?;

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

    async fn file_node(&self, ctx: &Context<'_>, id: Uuid) -> Result<FileNodeObject<'_>> {
        let target_user = ctx.user_opt();

        Ok(commands::get_file_node_by_id(id)
            .await?
            .with_user(&self.0)?
            .with_visibility_to(target_user)
            .map(FileNodeObject)?)
    }

    async fn created_at(&self) -> OffsetDateTime {
        self.0.created_at
    }

    async fn updated_at(&self) -> Option<OffsetDateTime> {
        self.0.updated_at
    }
}
