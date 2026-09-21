use std::net::IpAddr;

use async_graphql::Context;

use crate::locales::L10n;
use crate::models::{Application, FileAccess, Session, User};

pub trait ContextExt {
    fn application(&self) -> &Application<'_>;

    fn client_ip(&self) -> &IpAddr;

    fn file_access(&self) -> &FileAccess<'_>;

    fn file_access_opt(&self) -> Option<&FileAccess<'_>>;

    fn l10n(&self) -> &L10n;

    fn session(&self) -> &Session<'_>;

    #[allow(dead_code)]
    fn session_opt(&self) -> Option<&Session<'_>>;

    fn user(&self) -> &User<'_>;

    fn user_opt(&self) -> Option<&User<'_>>;
}

impl ContextExt for Context<'_> {
    fn application(&self) -> &Application<'_> {
        self.data_unchecked::<Application<'_>>()
    }

    fn client_ip(&self) -> &IpAddr {
        self.data_unchecked::<IpAddr>()
    }

    fn file_access(&self) -> &FileAccess<'_> {
        self.data_unchecked()
    }

    fn file_access_opt(&self) -> Option<&FileAccess<'_>> {
        self.data_opt()
    }

    fn l10n(&self) -> &L10n {
        self.data_unchecked::<L10n>()
    }

    fn session(&self) -> &Session<'_> {
        self.data_unchecked::<Session<'_>>()
    }

    fn session_opt(&self) -> Option<&Session<'_>> {
        self.data_opt::<Session<'_>>()
    }

    fn user(&self) -> &User<'_> {
        self.data_unchecked::<User<'_>>()
    }

    fn user_opt(&self) -> Option<&User<'_>> {
        self.data_opt::<User<'_>>()
    }
}
