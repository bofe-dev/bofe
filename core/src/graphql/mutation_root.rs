use async_graphql::dynamic::indexmap::IndexMap;
use async_graphql::{Context, Error, ErrorExtensions, InputType, Name, Object, Result, Value};
use convert_case::{Case, Casing};
use validator::ValidationErrors;

use crate::commands;
use crate::constants::*;
use crate::params::{SessionParams, UserParams};

use super::context::ContextExt;
use super::guards::{GuestGuard, UserGuard};
use super::objects::{SessionObject, UserObject};

pub struct MutationRoot;

#[Object]
impl MutationRoot {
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

    #[graphql(guard = "UserGuard")]
    async fn delete_session(&self, ctx: &Context<'_>) -> Result<bool> {
        let session = ctx.session();

        commands::delete_session(session)
            .await
            .map_err(|_| to_mutation_error(KEY_TEXT_FAILED_TO_DELETE_SESSION, None))
    }

    #[graphql(guard = "UserGuard")]
    async fn refresh_session(&self, ctx: &Context<'_>) -> Result<SessionObject<'_>> {
        let session = ctx.session();

        commands::refresh_session(session)
            .await
            .map(SessionObject)
            .map_err(|_| to_mutation_error(KEY_TEXT_FAILED_TO_REFRESH_SESSION, None))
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
