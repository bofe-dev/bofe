use std::net::IpAddr;
use std::str::FromStr;

use apalis::prelude::BoxDynError;
use apalis_cron::Tick;

use bofe_core::commands;
use bofe_core::jobs::*;

use crate::ip_geo::IpGeo;
use crate::mailer::{self, admin_mailer};

#[tracing::instrument(skip_all)]
pub async fn notify_usage_billings(_tick: Tick) -> Result<(), BoxDynError> {
    commands::notify_usage_billings().await?;

    Ok(())
}

#[tracing::instrument(skip_all)]
pub async fn new_confirmation(job: NewConfirmationJob) -> Result<(), BoxDynError> {
    let confirmation = commands::get_confirmation_by_id(job.confirmation_id).await?;

    mailer::send_new_confirmation_email(&confirmation, &job.code).await?;

    Ok(())
}

#[tracing::instrument(skip_all)]
pub async fn new_session(job: NewSessionJob) -> Result<(), BoxDynError> {
    let mut session = commands::get_session_by_id(job.session_id).await?;
    let ip_geo = IpGeo::new();

    if let Ok(ip_addr) = IpAddr::from_str(&session.ip_address)
        && !ip_addr.is_loopback()
        && !ip_addr.is_multicast()
        && !ip_addr.is_unspecified()
    {
        let result = ip_geo.info(ip_addr).await;

        if let Ok(ip_geo_info) = result {
            let result = commands::update_session_location(
                &session,
                ip_geo_info.location.country_code2,
                &ip_geo_info.location.state_prov,
                &ip_geo_info.location.city,
            )
            .await;

            if let Ok(updated_session) = result {
                session = updated_session
            }
        }
    };

    mailer::send_new_session_email(&session).await?;

    Ok(())
}

#[tracing::instrument(skip_all)]
pub async fn new_user(job: NewUserJob) -> Result<(), BoxDynError> {
    let user = commands::get_user_by_id(job.user_id).await?;

    let _ = admin_mailer::send_new_user_email(&user).await;

    mailer::send_welcome_email(&user).await?;

    Ok(())
}

#[tracing::instrument(skip_all)]
pub async fn new_password(job: NewPasswordJob) -> Result<(), BoxDynError> {
    let user = commands::get_user_by_id(job.user_id).await?;

    mailer::send_new_password_email(&user, &job.password).await?;

    Ok(())
}

#[tracing::instrument(skip_all)]
pub async fn password_changed(job: PasswordChangedJob) -> Result<(), BoxDynError> {
    let user = commands::get_user_by_id(job.user_id).await?;

    mailer::send_password_changed_email(&user).await?;

    Ok(())
}

#[tracing::instrument(skip_all)]
pub async fn usage_billing_changed(job: UsageBillingChangedJob) -> Result<(), BoxDynError> {
    let user = commands::get_user_by_id(job.user_id).await?;

    let _ = commands::insert_usage_billing(&user, job.started_at).await;

    Ok(())
}
