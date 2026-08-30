use async_graphql::Object;
use chrono::{DateTime, Utc};

use crate::Info;

mod application_object;
mod session_object;
mod user_object;

pub use application_object::ApplicationObject;
pub use session_object::SessionObject;
pub use user_object::UserObject;

pub struct InfoObject(pub Info);

#[Object]
impl InfoObject {
    async fn built_at(&self) -> DateTime<Utc> {
        self.0.built_at
    }

    async fn version(&self) -> &str {
        &self.0.version
    }
}
