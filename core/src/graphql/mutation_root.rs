use async_graphql::dynamic::indexmap::IndexMap;
use async_graphql::{Context, Error, ErrorExtensions, InputType, Name, Object, Result, Upload, Value};
use convert_case::{Case, Casing};
use uuid::Uuid;
use validator::ValidationErrors;

use crate::commands;
use crate::constants::*;
use crate::enums::FileNodeVisibility;
use crate::graphql::ByteSizeScalar;
use crate::params::*;

use super::context::ContextExt;
use super::guards::{GuestGuard, UserGuard};
use super::objects::*;

pub struct MutationRoot;

#[Object]
impl MutationRoot {
    #[graphql(guard = "UserGuard::default()")]
    async fn cancel_polar_subscription<'a>(&self, ctx: &'a Context<'a>) -> Result<UserObject<'a>> {
        let user = ctx.user();
        let l10n = ctx.l10n();

        commands::cancel_user_polar_subscription(user)
            .await
            .map(UserObject)
            .or_mutation_error(&l10n.text(KEY_TEXT_FAILED_TO_CANCEL_POLAR_SUBSCRIPTION))
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn confirm_email(&self, ctx: &Context<'_>, params: ConfirmationParams) -> Result<UserObject<'_>> {
        let user = ctx.user();
        let l10n = ctx.l10n();

        commands::confirm_user_email(user, params)
            .await
            .map(UserObject)
            .map_err(|_| to_mutation_error(&l10n.text(KEY_TEXT_FAILED_TO_CONFIRM_EMAIL), None))
    }

    #[graphql(guard = "GuestGuard")]
    async fn confirm_password_reset(&self, ctx: &Context<'_>, params: ConfirmationParams) -> Result<bool> {
        let l10n = ctx.l10n();

        commands::confirm_user_password_reset(params)
            .await
            .map(|_| true)
            .map_err(|_| to_mutation_error(&l10n.text(KEY_TEXT_FAILED_TO_CONFIRM_PASSWORD_RESET), None))
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn create_favorite(&self, ctx: &Context<'_>, file_node_id: Uuid) -> Result<FavoriteObject> {
        let user = ctx.user();
        let l10n = ctx.l10n();
        let error_message = l10n.text(KEY_TEXT_FAILED_TO_CREATE_FAVORITE);

        let file_node = commands::get_file_node_by_id(file_node_id)
            .await
            .and_then(|f| f.with_visibility_to(Some(user)))
            .or_mutation_error(&error_message)?;

        commands::insert_favorite(user, &file_node)
            .await
            .map(FavoriteObject)
            .or_mutation_error(&error_message)
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn create_file_session(
        &self,
        ctx: &Context<'_>,
        file_application_id: Uuid,
        file_node_id: Uuid,
    ) -> Result<FileSessionObject<'_>> {
        let session = ctx.session();
        let user = ctx.user();
        let ip_address = ctx.client_ip();
        let l10n = ctx.l10n();
        let error_message = l10n.text(KEY_TEXT_FAILED_TO_CREATE_FILE_SESSION);

        let (file_application, file_node) =
            tokio::try_join!(commands::get_file_application_by_id(file_application_id), async {
                commands::get_file_by_id(file_node_id)
                    .await?
                    .with_visibility_to(Some(user))
            })
            .or_mutation_error(&error_message)?;

        commands::insert_file_session(&file_application, session, &file_node, ip_address)
            .await
            .map(FileSessionObject)
            .or_mutation_error(&error_message)
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn create_folder(&self, ctx: &Context<'_>, params: FolderParams) -> Result<FileNodeObject<'_>> {
        let user = ctx.user();
        let l10n = ctx.l10n();

        commands::insert_folder(user, params)
            .await
            .map(FileNodeObject)
            .or_mutation_error(&l10n.text(KEY_TEXT_FAILED_TO_CREATE_FOLDER))
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn create_label(&self, ctx: &Context<'_>, params: LabelParams) -> Result<LabelObject<'_>> {
        let user = ctx.user();
        let l10n = ctx.l10n();

        commands::insert_label(user, params)
            .await
            .map(LabelObject)
            .or_mutation_error(&l10n.text(KEY_TEXT_FAILED_TO_CREATE_LABEL))
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn create_polar_checkout_for_subscription(
        &self,
        ctx: &Context<'_>,
        total_space: ByteSizeScalar,
    ) -> Result<PolarCheckoutSessionObject> {
        let user = ctx.user();
        let l10n = ctx.l10n();
        let client_ip = ctx.client_ip();

        commands::create_polar_checkout_for_subscription(user, *client_ip, total_space.0)
            .await
            .map(PolarCheckoutSessionObject)
            .or_mutation_error(&l10n.text(KEY_TEXT_FAILED_TO_CREATE_POLAR_CHECKOUT_SESSION))
    }

    #[graphql(guard = "GuestGuard")]
    async fn create_session(&self, ctx: &Context<'_>, params: SessionParams) -> Result<SessionObject<'_>> {
        let application = ctx.application();
        let ip_address = ctx.client_ip();
        let l10n = ctx.l10n();

        commands::insert_session(application, ip_address, params)
            .await
            .map(SessionObject)
            .map_err(|errors| to_mutation_error(&l10n.text(KEY_TEXT_FAILED_TO_CREATE_SESSION), Some(errors)))
    }

    #[graphql(guard = "GuestGuard")]
    async fn create_user(&self, ctx: &Context<'_>, params: UserParams) -> Result<UserObject<'_>> {
        let l10n = ctx.l10n();

        commands::insert_user(params)
            .await
            .map(UserObject)
            .map_err(|errors| to_mutation_error(&l10n.text(KEY_TEXT_FAILED_TO_CREATE_USER), Some(errors)))
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn delete_favorite(&self, ctx: &Context<'_>, id: Uuid) -> Result<bool> {
        let user = ctx.user();
        let l10n = ctx.l10n();
        let error_message = l10n.text(KEY_TEXT_FAILED_TO_DELETE_FAVORITE);

        let favorite = commands::get_favorite_by_id(id)
            .await
            .and_then(|f| f.with_user(user))
            .or_mutation_error(&error_message)?;

        commands::delete_favorite(&favorite)
            .await
            .or_mutation_error(&error_message)
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn delete_file_node(&self, ctx: &Context<'_>, id: Uuid) -> Result<bool> {
        let user = ctx.user();
        let l10n = ctx.l10n();

        let file_node = commands::get_file_node_by_user_and_id(user, id, Some(user))
            .await
            .map_err(|_| to_mutation_error(&l10n.text(KEY_TEXT_FAILED_TO_DELETE_FILE_NODE), None))?;

        commands::delete_file_node(&file_node)
            .await
            .map_err(|_| to_mutation_error(&l10n.text(KEY_TEXT_FAILED_TO_DELETE_FILE_NODE), None))
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn delete_label(&self, ctx: &Context<'_>, id: Uuid) -> Result<bool> {
        let user = ctx.user();
        let l10n = ctx.l10n();
        let error_message = l10n.text(KEY_TEXT_FAILED_TO_DELETE_LABEL);

        let label = commands::get_label_by_id(id)
            .await
            .and_then(|label| label.with_user(user))
            .or_mutation_error(&error_message)?;

        commands::delete_label(&label).await.or_mutation_error(&error_message)
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn delete_session(&self, ctx: &Context<'_>) -> Result<bool> {
        let session = ctx.session();
        let l10n = ctx.l10n();

        commands::delete_session(session)
            .await
            .map_err(|_| to_mutation_error(&l10n.text(KEY_TEXT_FAILED_TO_DELETE_SESSION), None))
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn empty_trash(&self, ctx: &Context<'_>) -> Result<bool> {
        let user = ctx.user();
        let l10n = ctx.l10n();

        commands::empty_trash(user)
            .await
            .or_mutation_error(&l10n.text(KEY_TEXT_FAILED_TO_EMPTY_TRASH))
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn move_file_node_to_trash(&self, ctx: &Context<'_>, id: Uuid) -> Result<FileNodeObject<'_>> {
        let user = ctx.user();
        let l10n = ctx.l10n();
        let error_message = l10n.text(KEY_TEXT_FAILED_TO_MOVE_FILE_NODE_TO_TRASH);

        let file_node = commands::get_file_node_by_id(id)
            .await
            .and_then(|f| f.with_user(user))
            .or_mutation_error(&error_message)?;

        commands::move_file_node_to_trash(&file_node)
            .await
            .map(FileNodeObject)
            .or_mutation_error(&error_message)
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn refresh_session(&self, ctx: &Context<'_>) -> Result<SessionObject<'_>> {
        let session = ctx.session();
        let l10n = ctx.l10n();

        commands::refresh_session(session)
            .await
            .map(SessionObject)
            .map_err(|_| to_mutation_error(&l10n.text(KEY_TEXT_FAILED_TO_REFRESH_SESSION), None))
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn restore_file_node_from_trash(&self, ctx: &Context<'_>, id: Uuid) -> Result<FileNodeObject<'_>> {
        let user = ctx.user();
        let l10n = ctx.l10n();
        let error_message = l10n.text(KEY_TEXT_FAILED_TO_RESTORE_FILE_NODE_FROM_TRASH);

        let file_node = commands::get_trashed_file_node_by_id(id)
            .await
            .and_then(|f| f.with_user(user))
            .or_mutation_error(&error_message)?;

        commands::restore_file_node_from_trash(&file_node)
            .await
            .map(FileNodeObject)
            .or_mutation_error(&error_message)
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn restore_polar_subscription<'a>(&self, ctx: &'a Context<'a>) -> Result<UserObject<'a>> {
        let user = ctx.user();
        let l10n = ctx.l10n();

        commands::restore_user_polar_subscription(user)
            .await
            .map(UserObject)
            .or_mutation_error(&l10n.text(KEY_TEXT_FAILED_TO_RESTORE_POLAR_SUBSCRIPTION))
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn send_email_confirmation(&self, ctx: &Context<'_>) -> Result<ConfirmationObject<'_>> {
        let user = ctx.user();
        let l10n = ctx.l10n();

        commands::send_user_email_confirmation(user)
            .await
            .map(ConfirmationObject)
            .map_err(|_| to_mutation_error(&l10n.text(KEY_TEXT_FAILED_TO_SEND_CONFIRMATION), None))
    }

    #[graphql(guard = "GuestGuard")]
    async fn send_password_reset_confirmation(
        &self,
        ctx: &Context<'_>,
        params: ResetPasswordParams,
    ) -> Result<ConfirmationObject<'_>> {
        let l10n = ctx.l10n();

        commands::send_user_password_reset_confirmation(params)
            .await
            .map(ConfirmationObject)
            .map_err(|_| to_mutation_error(&l10n.text(KEY_TEXT_FAILED_TO_SEND_CONFIRMATION), None))
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn update_email(
        &self,
        ctx: &Context<'_>,
        password: String,
        params: UpdateEmailParams,
    ) -> Result<UserObject<'_>> {
        let user = ctx.user();
        let l10n = ctx.l10n();

        if !user.verify_password(&password) {
            return Err(to_mutation_error(&l10n.text(KEY_TEXT_FAILED_TO_UPDATE_EMAIL), None));
        }

        commands::update_user_email(user, params)
            .await
            .map(UserObject)
            .map_err(|errors| to_mutation_error(&l10n.text(KEY_TEXT_FAILED_TO_UPDATE_EMAIL), Some(errors)))
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn update_file_node(
        &self,
        ctx: &Context<'_>,
        id: Uuid,
        params: UpdateFileNodeParams,
    ) -> Result<FileNodeObject<'_>> {
        let user = ctx.user();
        let l10n = ctx.l10n();
        let error_message = l10n.text(KEY_TEXT_FAILED_TO_UPDATE_FILE_NODE);

        let file_node = commands::get_file_node_by_id(id)
            .await
            .and_then(|f| f.with_user(user))
            .or_mutation_error(&error_message)?;

        commands::update_file_node(&file_node, params)
            .await
            .map(FileNodeObject)
            .or_mutation_error(&error_message)
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn update_file_node_labels(
        &self,
        ctx: &Context<'_>,
        id: Uuid,
        label_ids: Vec<Uuid>,
    ) -> Result<FileNodeObject<'_>> {
        let user = ctx.user();
        let l10n = ctx.l10n();
        let error_message = l10n.text(KEY_TEXT_FAILED_TO_UPDATE_FILE_NODE);

        let file_node = commands::get_file_node_by_id(id)
            .await
            .and_then(|f| f.with_user(user))
            .or_mutation_error(&error_message)?;

        commands::update_file_node_labels(&file_node, &label_ids)
            .await
            .map(FileNodeObject)
            .or_mutation_error(&error_message)
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn update_file_node_name(&self, ctx: &Context<'_>, id: Uuid, name: String) -> Result<FileNodeObject<'_>> {
        let user = ctx.user();
        let l10n = ctx.l10n();
        let error_message = l10n.text(KEY_TEXT_FAILED_TO_UPDATE_FILE_NODE);

        let file_node = commands::get_file_node_by_id(id)
            .await
            .and_then(|f| f.with_user(user))
            .or_mutation_error(&error_message)?;

        commands::update_file_node_name(&file_node, &name)
            .await
            .map(FileNodeObject)
            .or_mutation_error(&error_message)
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn update_file_node_parent(
        &self,
        ctx: &Context<'_>,
        id: Uuid,
        parent_id: Option<Uuid>,
    ) -> Result<FileNodeObject<'_>> {
        let user = ctx.user();
        let l10n = ctx.l10n();
        let error_message = l10n.text(KEY_TEXT_FAILED_TO_UPDATE_FILE_NODE);

        let file_node = commands::get_file_node_by_id(id)
            .await
            .and_then(|f| f.with_user(user))
            .or_mutation_error(&error_message)?;

        let parent = if let Some(id) = parent_id {
            Some(
                &commands::get_folder_by_id(id)
                    .await
                    .and_then(|f| f.with_user(user))
                    .or_mutation_error(&error_message)?,
            )
        } else {
            None
        };

        commands::update_file_node_parent(&file_node, parent)
            .await
            .map(FileNodeObject)
            .or_mutation_error(&error_message)
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn update_file_node_visibility(
        &self,
        ctx: &Context<'_>,
        id: Uuid,
        visibility: FileNodeVisibility,
    ) -> Result<FileNodeObject<'_>> {
        let user = ctx.user();
        let l10n = ctx.l10n();
        let error_message = l10n.text(KEY_TEXT_FAILED_TO_UPDATE_FILE_NODE);

        let file_node = commands::get_file_node_by_id(id)
            .await
            .and_then(|f| f.with_user(user))
            .or_mutation_error(&error_message)?;

        commands::update_file_node_visibility(&file_node, visibility)
            .await
            .map(FileNodeObject)
            .or_mutation_error(&error_message)
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn update_file_content(&self, ctx: &Context<'_>, id: Uuid, file: Upload) -> Result<FileNodeObject<'_>> {
        let user = ctx.user();
        let l10n = ctx.l10n();
        let error_message = l10n.text(KEY_TEXT_FAILED_TO_UPLOAD_FILE);

        let file = file.value(ctx)?;

        let (file_node, blob) = tokio::try_join!(
            async { commands::get_file_by_id(id).await?.with_user(user) },
            commands::get_or_insert_blob(&file.content)
        )
        .or_mutation_error(&error_message)?;

        commands::update_file_blob(&file_node, &blob)
            .await
            .map(FileNodeObject)
            .or_mutation_error(&error_message)
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn update_password(&self, ctx: &Context<'_>, params: UpdatePasswordParams) -> Result<UserObject<'_>> {
        let user = ctx.user();
        let l10n = ctx.l10n();

        commands::update_user_password(user, params)
            .await
            .map(UserObject)
            .map_err(|errors| to_mutation_error(&l10n.text(KEY_TEXT_FAILED_TO_UPDATE_PASSWORD), Some(errors)))
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn update_profile(&self, ctx: &Context<'_>, params: UpdateProfileParams) -> Result<UserObject<'_>> {
        let user = ctx.user();
        let l10n = ctx.l10n();

        commands::update_user_profile(user, params)
            .await
            .map(UserObject)
            .map_err(|errors| to_mutation_error(&l10n.text(KEY_TEXT_FAILED_TO_UPDATE_USER_PROFILE), Some(errors)))
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn update_total_space<'a>(
        &self,
        ctx: &'a Context<'a>,
        total_space: ByteSizeScalar,
    ) -> Result<UserObject<'a>> {
        let user = ctx.user();
        let l10n = ctx.l10n();

        commands::update_user_total_space(user, total_space.0)
            .await
            .map(UserObject)
            .or_mutation_error(&l10n.text(KEY_TEXT_FAILED_TO_UPDATE_TOTAL_SPACE))
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn upload_avatar_image(&self, ctx: &Context<'_>, file: Option<Upload>) -> Result<UserObject<'_>> {
        let user = ctx.user();
        let l10n = ctx.l10n();
        let error_message = l10n.text(KEY_TEXT_FAILED_TO_UPLOAD_FILE);

        let blob = if let Some(file) = file {
            let file = file.value(ctx)?;

            Some(
                &commands::get_or_insert_blob(&file.content)
                    .await
                    .or_mutation_error(&error_message)?,
            )
        } else {
            None
        };

        commands::update_user_avatar_image(user, blob)
            .await
            .map(UserObject)
            .or_mutation_error(&error_message)
    }

    #[graphql(guard = "UserGuard::default()")]
    async fn upload_file(
        &self,
        ctx: &Context<'_>,
        parent_id: Option<Uuid>,
        file: Upload,
    ) -> Result<FileNodeObject<'_>> {
        let user = ctx.user();
        let l10n = ctx.l10n();

        let file = file.value(ctx)?;

        let blob = commands::get_or_insert_blob(&file.content)
            .await
            .map_err(|_| to_mutation_error(&l10n.text(KEY_TEXT_FAILED_TO_UPLOAD_FILE), None))?;

        commands::insert_file(user, parent_id, &blob, &file.filename)
            .await
            .map(FileNodeObject)
            .map_err(|_| to_mutation_error(&l10n.text(KEY_TEXT_FAILED_TO_UPLOAD_FILE), None))
    }
}

trait OrMutationError<T> {
    fn or_mutation_error(self, message: &str) -> Result<T, Error>;
}

impl<T> OrMutationError<T> for Option<T> {
    fn or_mutation_error(self, message: &str) -> Result<T, Error> {
        self.ok_or_else(|| to_mutation_error(message, None))
    }
}

impl<T, E> OrMutationError<T> for Result<T, E>
where
    E: ToMutationError,
{
    fn or_mutation_error(self, message: &str) -> Result<T, Error> {
        self.map_err(|error| error.to_mutation_error(message))
    }
}

trait ToMutationError {
    fn to_mutation_error(&self, message: &str) -> Error {
        to_mutation_error(message, None)
    }
}

impl ToMutationError for anyhow::Error {}

impl ToMutationError for sqlx::Error {}

impl ToMutationError for validator::ValidationErrors {
    fn to_mutation_error(&self, message: &str) -> Error {
        to_mutation_error(message, Some(self.clone()))
    }
}

fn to_mutation_error(message: &str, errors: Option<ValidationErrors>) -> Error {
    let error = Error::new(message);

    if let Some(errors) = errors {
        let params_err = Value::Object(
            errors
                .field_errors()
                .iter()
                .map(|(field, errors)| {
                    let error = &errors[0];
                    let mut details = IndexMap::new();
                    let mut details_args = IndexMap::new();

                    for (key, value) in error.params.iter() {
                        details_args.insert(Name::new(key.to_case(Case::Camel)), value.to_value());
                    }

                    details.insert(Name::new("code"), Value::from(error.code.clone()));
                    details.insert(Name::new("message"), Value::from(error.message.clone()));
                    details.insert(Name::new("args"), Value::Object(details_args));

                    (Name::new(field.to_case(Case::Camel)), Value::from(details))
                })
                .collect(),
        );

        error.extend_with(|_, e| e.set("params", params_err))
    } else {
        error
    }
}
