mod favorite_object;
mod file_application_object;
mod file_node_object;
mod file_session_object;
mod label_object;
mod polar_objects;
mod session_object;
mod user_object;

use async_graphql::{ID, Object};
use time::OffsetDateTime;

use crate::Info;
use crate::models::Confirmation;

pub use favorite_object::FavoriteObject;
pub use file_application_object::FileApplicationObject;
pub use file_node_object::FileNodeObject;
pub use file_session_object::FileSessionObject;
pub use label_object::LabelObject;
pub use polar_objects::PolarCheckoutSessionObject;
pub use session_object::SessionObject;
pub use user_object::UserObject;

pub struct ConfirmationObject<'a>(pub Confirmation<'a>);

#[Object]
impl ConfirmationObject<'_> {
    async fn id(&self) -> ID {
        self.0.id.into()
    }

    async fn created_at(&self) -> OffsetDateTime {
        self.0.created_at
    }

    async fn updated_at(&self) -> Option<OffsetDateTime> {
        self.0.updated_at
    }
}

pub struct InfoObject(pub Info);

#[Object]
impl InfoObject {
    async fn built_at(&self) -> OffsetDateTime {
        self.0.built_at
    }

    async fn version(&self) -> &str {
        &self.0.version
    }

    async fn environment(&self) -> &str {
        &self.0.environment
    }
}
