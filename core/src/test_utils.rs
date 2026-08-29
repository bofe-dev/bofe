use fake::Fake;
use fake::faker::name::en::Name;
use fake::uuid::UUIDv4;
use uuid::Uuid;

use crate::commands;
use crate::models::Application;
use crate::params::ApplicationParams;

pub fn fake_name() -> String {
    let mut name: String = Name().fake_with_rng(&mut rand::rng());

    name.truncate(255);

    name
}

pub fn fake_uuid() -> Uuid {
    UUIDv4.fake_with_rng(&mut rand::rng())
}

pub async fn insert_test_application<'a>() -> Application<'a> {
    let name = fake_name();

    commands::insert_application(ApplicationParams { name, expires_at: None })
        .await
        .expect("Could not insert application")
}
