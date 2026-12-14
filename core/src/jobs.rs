use apalis_redis::RedisStorage;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use apalis::prelude::TaskSink;

use crate::config::MONITOR_CONFIG;

use crate::models::{Confirmation, Session, User};

pub struct JobsStorage {
    pub new_confirmation: RedisStorage<NewConfirmationJob>,
    pub new_password: RedisStorage<NewPasswordJob>,
    pub new_session: RedisStorage<NewSessionJob>,
    pub new_user: RedisStorage<NewUserJob>,
    pub password_changed: RedisStorage<PasswordChangedJob>,
    pub usage_billing_changed: RedisStorage<UsageBillingChangedJob>,
}

impl JobsStorage {
    pub(crate) async fn new() -> Self {
        Self {
            new_confirmation: Self::storage().await,
            new_password: Self::storage().await,
            new_session: Self::storage().await,
            new_user: Self::storage().await,
            password_changed: Self::storage().await,
            usage_billing_changed: Self::storage().await,
        }
    }

    async fn storage<T: Serialize + for<'de> Deserialize<'de>>() -> RedisStorage<T> {
        let conn = apalis_redis::connect(MONITOR_CONFIG.redis_url.clone())
            .await
            .expect("Could not connect to Redis Jobs DB");

        RedisStorage::new(conn)
    }

    pub(crate) async fn push_new_confirmation(&self, confirmation: &Confirmation<'_>, code: &str) {
        self.new_confirmation
            .clone()
            .push(NewConfirmationJob {
                confirmation_id: confirmation.id,
                code: code.to_owned(),
            })
            .await
            .expect("Could not store job");
    }

    pub(crate) async fn push_new_password(&self, user: &User<'_>, password: &str) {
        self.new_password
            .clone()
            .push(NewPasswordJob {
                user_id: user.id,
                password: password.to_owned(),
            })
            .await
            .expect("Could not store job");
    }

    pub(crate) async fn push_new_session(&self, session: &Session<'_>) {
        self.new_session
            .clone()
            .push(NewSessionJob { session_id: session.id })
            .await
            .expect("Could not store job");
    }

    pub(crate) async fn push_new_user(&self, user: &User<'_>) {
        self.new_user
            .clone()
            .push(NewUserJob { user_id: user.id })
            .await
            .expect("Could not store job");
    }

    pub(crate) async fn push_password_changed(&self, user: &User<'_>) {
        self.password_changed
            .clone()
            .push(PasswordChangedJob { user_id: user.id })
            .await
            .expect("Could not store job");
    }

    pub(crate) async fn push_usage_billing_changed(&self, user: &User<'_>) {
        self.usage_billing_changed
            .clone()
            .push(UsageBillingChangedJob {
                user_id: user.id,
                started_at: OffsetDateTime::now_utc(),
            })
            .await
            .expect("Could not store job");
    }
}

#[derive(Deserialize, Serialize)]
pub struct NewConfirmationJob {
    pub confirmation_id: Uuid,
    pub code: String,
}

#[derive(Deserialize, Serialize)]
pub struct NewPasswordJob {
    pub user_id: Uuid,
    pub password: String,
}

#[derive(Deserialize, Serialize)]
pub struct NewSessionJob {
    pub session_id: Uuid,
}

#[derive(Deserialize, Serialize)]
pub struct NewUserJob {
    pub user_id: Uuid,
}

#[derive(Deserialize, Serialize)]
pub struct PasswordChangedJob {
    pub user_id: Uuid,
}

#[derive(Deserialize, Serialize)]
pub struct UsageBillingChangedJob {
    pub user_id: Uuid,
    #[serde(with = "time::serde::rfc3339")]
    pub started_at: OffsetDateTime,
}
