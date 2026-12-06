use std::time::Duration;

use apalis::layers::WorkerBuilderExt;
use apalis::layers::opentelemetry::OpenTelemetryMetricsLayer;
use apalis::prelude::{Monitor, WorkerBuilder};
use apalis_cron::CronScheduler;
use apalis_cron::builder::schedule;
use tokio::signal::unix::SignalKind;
use tracing::info;

mod config;
mod constants;
mod handlers;
mod ip_geo;
mod mailer;

#[tokio::main]
async fn main() {
    let _guard = bofe_core::tracing::start_tracing_subscriber("bofe-workers");

    info!("Monitor starting");

    let mut sigint = tokio::signal::unix::signal(SignalKind::interrupt()).expect("Could not create sigint listener");
    let mut sigterm = tokio::signal::unix::signal(SignalKind::terminate()).expect("Could not create sigterm listener");

    let jobs_storage = bofe_core::jobs_storage().await;

    let nofify_usage_billings_worker = |index| {
        let daily_schedule = schedule().each().day().at("00:00").build();

        WorkerBuilder::new(format!("notify-usage-billings-{index}"))
            .backend(CronScheduler::new(daily_schedule))
            .layer(OpenTelemetryMetricsLayer::default())
            .enable_tracing()
            .concurrency(1)
            .build(handlers::notify_usage_billings)
    };

    let new_confirmation_worker = |index| {
        WorkerBuilder::new(format!("new-confirmation-{index}"))
            .backend(jobs_storage.new_confirmation.clone())
            .layer(OpenTelemetryMetricsLayer::default())
            .enable_tracing()
            .concurrency(1)
            .build(handlers::new_confirmation)
    };

    let new_password_worker = |index| {
        WorkerBuilder::new(format!("new-password-{index}"))
            .backend(jobs_storage.new_password.clone())
            .layer(OpenTelemetryMetricsLayer::default())
            .enable_tracing()
            .concurrency(1)
            .build(handlers::new_password)
    };

    let new_session_worker = |index| {
        WorkerBuilder::new(format!("new-session-{index}"))
            .backend(jobs_storage.new_session.clone())
            .layer(OpenTelemetryMetricsLayer::default())
            .enable_tracing()
            .concurrency(1)
            .build(handlers::new_session)
    };

    let new_user_worker = |index| {
        WorkerBuilder::new(format!("new-user-{index}"))
            .backend(jobs_storage.new_user.clone())
            .layer(OpenTelemetryMetricsLayer::default())
            .enable_tracing()
            .concurrency(1)
            .build(handlers::new_user)
    };

    let password_changed_worker = |index| {
        WorkerBuilder::new(format!("password-changed-{index}"))
            .backend(jobs_storage.password_changed.clone())
            .layer(OpenTelemetryMetricsLayer::default())
            .enable_tracing()
            .concurrency(1)
            .build(handlers::password_changed)
    };

    let usage_billing_changed_worker = |index| {
        WorkerBuilder::new(format!("usage-billing-changed-{index}"))
            .backend(jobs_storage.usage_billing_changed.clone())
            .layer(OpenTelemetryMetricsLayer::default())
            .enable_tracing()
            .concurrency(1)
            .build(handlers::usage_billing_changed)
    };

    Monitor::new()
        .register(nofify_usage_billings_worker)
        .register(new_confirmation_worker)
        .register(new_password_worker)
        .register(new_session_worker)
        .register(new_user_worker)
        .register(password_changed_worker)
        .register(usage_billing_changed_worker)
        .shutdown_timeout(Duration::from_millis(10000))
        .run_with_signal(async {
            info!("Monitor started");

            tokio::select! {
                _ = sigint.recv() => info!("Received SIGINT."),
                _ = sigterm.recv() => info!("Received SIGTERM."),
            };

            info!("Monitor shutting down");

            Ok(())
        })
        .await
        .expect("Monitor failed");

    info!("Monitor shutdown complete");
}
