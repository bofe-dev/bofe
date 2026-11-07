use async_graphql::{EmptySubscription, Schema, SchemaBuilder};

mod context;
mod guards;
mod mutation_root;
mod objects;
mod query_root;
mod scalars;

use mutation_root::MutationRoot;
use query_root::QueryRoot;

pub(crate) use scalars::ByteSizeScalar;

pub type GraphqlSchema = Schema<QueryRoot, MutationRoot, EmptySubscription>;

pub trait GraphqlSchemaExt {
    fn builder() -> SchemaBuilder<QueryRoot, MutationRoot, EmptySubscription>;
}

impl GraphqlSchemaExt for GraphqlSchema {
    fn builder() -> SchemaBuilder<QueryRoot, MutationRoot, EmptySubscription> {
        Schema::build(QueryRoot, MutationRoot, EmptySubscription)
    }
}
