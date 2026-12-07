mod config;
mod constants;
mod handlers;
mod ip_geo;
mod layers;
mod mailer;

use std::any::Any;
use std::time::Duration;

use apalis::layers::WorkerBuilderExt;
use apalis::layers::catch_panic::CatchPanicLayer;
use apalis::layers::limit::ConcurrencyLimitLayer;
use apalis::layers::opentelemetry::OpenTelemetryMetricsLayer;
use apalis::layers::tracing::TraceLayer;
use apalis::prelude::{Backend, Monitor, WorkerBuilder};
use apalis_core::backend::BackendConfig;
use apalis_core::error::AbortError;
use apalis_core::layers::{Identity, Stack};
use apalis_cron::CronScheduler;
use apalis_cron::builder::schedule;
use tokio::signal::unix::SignalKind;
use tracing::info;

use crate::layers::ConsumerSpanLayer;

type WorkerLayers = Stack<
    ConcurrencyLimitLayer,
    Stack<
        CatchPanicLayer<fn(&Box<dyn Any + Send>) -> AbortError, AbortError>,
        Stack<TraceLayer, Stack<OpenTelemetryMetricsLayer, Stack<ConsumerSpanLayer, Identity>>>,
    >,
>;

fn worker_builder<NB, NJ>(name: &str, index: usize, backend: NB) -> WorkerBuilder<NJ, NB, WorkerLayers>
where
    NB: Backend + BackendConfig<Args = NJ>,
{
    WorkerBuilder::new(format!("{name}-{index}"))
        .backend(backend)
        .layer(ConsumerSpanLayer::new(name))
        .layer(OpenTelemetryMetricsLayer::default())
        .enable_tracing()
        .catch_panic()
        .concurrency(1)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let tracing_guard = bofe_core::tracing::start_tracing_subscriber("bofe-workers");

    info!("Starting workers");

    let mut sigint = tokio::signal::unix::signal(SignalKind::interrupt())?;
    let mut sigterm = tokio::signal::unix::signal(SignalKind::terminate())?;

    let jobs_storage = bofe_core::jobs_storage().await;

    let nofify_usage_billings_worker = |index| {
        let daily_schedule = schedule().each().day().at("00:00").build();

        worker_builder(
            "notify-usage-billings-worker",
            index,
            CronScheduler::new(daily_schedule),
        )
        .build(handlers::notify_usage_billings)
    };

    let new_confirmation_worker = |index| {
        worker_builder("new-confirmation", index, jobs_storage.new_confirmation.clone())
            .build(handlers::new_confirmation)
    };

    let new_password_worker =
        |index| worker_builder("new-password", index, jobs_storage.new_password.clone()).build(handlers::new_password);

    let new_session_worker =
        |index| worker_builder("new-session", index, jobs_storage.new_session.clone()).build(handlers::new_session);

    let new_user_worker =
        |index| worker_builder("new-user", index, jobs_storage.new_user.clone()).build(handlers::new_user);

    let password_changed_worker = |index| {
        worker_builder("password-changed", index, jobs_storage.password_changed.clone())
            .build(handlers::password_changed)
    };

    let usage_billing_changed_worker = |index| {
        worker_builder(
            "usage-billing-changed",
            index,
            jobs_storage.usage_billing_changed.clone(),
        )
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
            info!("Workers started");

            tokio::select! {
                _ = tokio::signal::ctrl_c() => info!("Received Ctrl+C"),
                _ = sigint.recv() => info!("Received SIGINT."),
                _ = sigterm.recv() => info!("Received SIGTERM."),
            };

            info!("Shutting down workers...");

            Ok(())
        })
        .await?;

    info!("Shutdown complete");

    tracing_guard.shutdown();

    Ok(())
}
