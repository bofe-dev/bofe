use std::net::IpAddr;

use async_graphql::Context;

use crate::locales::L10n;
use crate::models::Application;

pub trait ContextExt {
    fn application(&self) -> &Application<'_>;

    #[allow(dead_code)]
    fn client_ip(&self) -> &IpAddr;

    #[allow(dead_code)]
    fn l10n(&self) -> &L10n;
}

impl ContextExt for Context<'_> {
    fn application(&self) -> &Application<'_> {
        self.data_unchecked::<Application<'_>>()
    }

    fn client_ip(&self) -> &IpAddr {
        self.data_unchecked::<IpAddr>()
    }

    fn l10n(&self) -> &L10n {
        self.data_unchecked::<L10n>()
    }
}
