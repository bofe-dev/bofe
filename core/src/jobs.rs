use apalis_redis::RedisStorage;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use apalis::prelude::TaskSink;

use crate::config::MONITOR_CONFIG;

use crate::models::User;

pub struct JobsStorage {
    pub new_user: RedisStorage<NewUserJob>,
}

impl JobsStorage {
    pub(crate) async fn new() -> Self {
        Self {
            new_user: Self::storage().await,
        }
    }

    async fn storage<T: Serialize + for<'de> Deserialize<'de>>() -> RedisStorage<T> {
        let conn = apalis_redis::connect(MONITOR_CONFIG.redis_url.clone())
            .await
            .expect("Could not connect to Redis Jobs DB");

        RedisStorage::new(conn)
    }

    pub(crate) async fn push_new_user(&self, user: &User<'_>) {
        self.new_user
            .clone()
            .push(NewUserJob { user_id: user.id })
            .await
            .expect("Could not store job");
    }
}

#[derive(Deserialize, Serialize)]
pub struct NewUserJob {
    pub user_id: Uuid,
}
