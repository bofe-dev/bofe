use async_graphql::dynamic::indexmap::IndexMap;
use async_graphql::{Context, Error, ErrorExtensions, InputType, Name, Object, Result, Value};
use convert_case::{Case, Casing};
use validator::ValidationErrors;

use crate::commands;
use crate::constants::KEY_TEXT_FAILED_TO_CREATE_USER;
use crate::graphql::context::ContextExt;
use crate::graphql::objects::UserObject;
use crate::params::UserParams;

pub struct MutationRoot;

#[Object]
impl MutationRoot {
    async fn create_user(&self, ctx: &Context<'_>, params: UserParams) -> Result<UserObject<'_>> {
        let l10n = ctx.l10n();

        commands::insert_user(params)
            .await
            .map(UserObject)
            .map_err(|errors| to_mutation_error(&l10n.text(KEY_TEXT_FAILED_TO_CREATE_USER), Some(errors)))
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
