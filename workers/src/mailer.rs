use std::borrow::Cow;
use std::collections::HashMap;

use lettre::message::header::ContentType;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

use bofe_core::locales::FluentValue;
use bofe_core::models::{Confirmation, Session, User};

use crate::config::MAILER_CONFIG;
use crate::constants::*;

pub async fn send_email(to: &str, subject: &str, body: &str) -> anyhow::Result<()> {
    if !MAILER_CONFIG.enable {
        return Ok(());
    }

    let message = Message::builder()
        .from(
            MAILER_CONFIG
                .sender_address
                .parse()
                .expect("Could not parse mailer sender address"),
        )
        .to(to.parse().expect("Could not parse recipient address"))
        .subject(subject)
        .header(ContentType::TEXT_PLAIN)
        .body(body.to_string())
        .expect("Could not build message");

    let credentials = Credentials::new(
        MAILER_CONFIG.smtp_username.to_owned(),
        MAILER_CONFIG.smtp_password.to_owned(),
    );

    match MAILER_CONFIG.smtp_security.as_str() {
        "tls" => AsyncSmtpTransport::<Tokio1Executor>::relay(&MAILER_CONFIG.smtp_address),
        "starttls" => AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&MAILER_CONFIG.smtp_address),
        _ => Ok(AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(
            MAILER_CONFIG.smtp_address.clone(),
        )),
    }
    .expect("Could not get SMTP transport builder")
    .credentials(credentials)
    .build()
    .send(message)
    .await?;

    Ok(())
}

pub async fn send_new_confirmation_email(confirmation: &Confirmation<'_>, code: &str) -> anyhow::Result<()> {
    let user = confirmation.user().await?;
    let l10n = user.language_code.to_l10n();

    let body_args = HashMap::from([
        (
            Cow::Borrowed(KEY_PARAM_USERNAME),
            FluentValue::String(user.username.clone()),
        ),
        (
            Cow::Borrowed(KEY_PARAM_ACTION),
            FluentValue::String(Cow::Owned(confirmation.action.to_string())),
        ),
        (Cow::Borrowed(KEY_PARAM_CODE), FluentValue::String(Cow::Borrowed(code))),
    ]);

    send_email(
        &user.email,
        &l10n.text(KEY_TEXT_NEW_CONFIRMATION_EMAIL_SUBJECT),
        &l10n.text_with_args(KEY_TEXT_NEW_CONFIRMATION_EMAIL_BODY, &body_args),
    )
    .await
}

pub async fn send_new_password_email(user: &User<'_>, password: &str) -> anyhow::Result<()> {
    let l10n = user.language_code.to_l10n();

    let body_args = HashMap::from([
        (
            Cow::Borrowed(KEY_PARAM_USERNAME),
            FluentValue::String(user.username.clone()),
        ),
        (
            Cow::Borrowed(KEY_PARAM_PASSWORD),
            FluentValue::String(Cow::Borrowed(password)),
        ),
        (
            Cow::Borrowed(KEY_PARAM_SUPPORT_EMAIL),
            FluentValue::String(Cow::Borrowed(&MAILER_CONFIG.support_email_address)),
        ),
    ]);

    send_email(
        &user.email,
        &l10n.text(KEY_TEXT_NEW_PASSWORD_EMAIL_SUBJECT),
        &l10n.text_with_args(KEY_TEXT_NEW_PASSWORD_EMAIL_BODY, &body_args),
    )
    .await
}

pub async fn send_new_session_email(session: &Session<'_>) -> anyhow::Result<()> {
    let user = session.user().await?;
    let l10n = user.language_code.to_l10n();

    let body_args = HashMap::from([
        (
            Cow::Borrowed(KEY_PARAM_USERNAME),
            FluentValue::String(user.username.clone()),
        ),
        (
            Cow::Borrowed(KEY_PARAM_LOCATION),
            FluentValue::String(Cow::Owned(session.location())),
        ),
        (
            Cow::Borrowed(KEY_PARAM_SUPPORT_EMAIL),
            FluentValue::String(Cow::Borrowed(&MAILER_CONFIG.support_email_address)),
        ),
    ]);

    send_email(
        &user.email,
        &l10n.text(KEY_TEXT_NEW_SESSION_EMAIL_SUBJECT),
        &l10n.text_with_args(KEY_TEXT_NEW_SESSION_EMAIL_BODY, &body_args),
    )
    .await
}

pub async fn send_password_changed_email(user: &User<'_>) -> anyhow::Result<()> {
    let l10n = user.language_code.to_l10n();

    let body_args = HashMap::from([
        (
            Cow::Borrowed(KEY_PARAM_USERNAME),
            FluentValue::String(user.username.clone()),
        ),
        (
            Cow::Borrowed(KEY_PARAM_SUPPORT_EMAIL),
            FluentValue::String(Cow::Borrowed(&MAILER_CONFIG.support_email_address)),
        ),
    ]);

    send_email(
        &user.email,
        &l10n.text(KEY_TEXT_PASSWORD_CHANGED_EMAIL_SUBJECT),
        &l10n.text_with_args(KEY_TEXT_PASSWORD_CHANGED_EMAIL_BODY, &body_args),
    )
    .await
}

pub async fn send_welcome_email(user: &User<'_>) -> anyhow::Result<()> {
    let l10n = user.language_code.to_l10n();

    let body_args = HashMap::from([
        (
            Cow::Borrowed(KEY_PARAM_USERNAME),
            FluentValue::String(user.username.clone()),
        ),
        (
            Cow::Borrowed(KEY_PARAM_SUPPORT_EMAIL),
            FluentValue::String(Cow::Borrowed(&MAILER_CONFIG.support_email_address)),
        ),
    ]);

    send_email(
        &user.email,
        &l10n.text(KEY_TEXT_WELCOME_EMAIL_SUBJECT),
        &l10n.text_with_args(KEY_TEXT_WELCOME_EMAIL_BODY, &body_args),
    )
    .await
}

pub mod admin_mailer {
    use super::*;

    pub async fn send_new_user_email(user: &User<'_>) -> anyhow::Result<()> {
        let message = format!(
            "Hello,

Someone has created a new user account with the following username: @{}",
            user.username
        );

        send_email(
            &MAILER_CONFIG.support_email_address,
            "(Admin) New user account created",
            &message,
        )
        .await
    }
}
