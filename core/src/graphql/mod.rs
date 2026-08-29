use async_graphql::{EmptyMutation, EmptySubscription, Schema, SchemaBuilder};

mod context;
mod objects;
mod query_root;

use query_root::QueryRoot;

pub type GraphqlSchema = Schema<QueryRoot, EmptyMutation, EmptySubscription>;

pub trait GraphqlSchemaExt {
    fn builder() -> SchemaBuilder<QueryRoot, EmptyMutation, EmptySubscription>;
}

impl GraphqlSchemaExt for GraphqlSchema {
    fn builder() -> SchemaBuilder<QueryRoot, EmptyMutation, EmptySubscription> {
        Schema::build(QueryRoot, EmptyMutation, EmptySubscription)
    }
}
