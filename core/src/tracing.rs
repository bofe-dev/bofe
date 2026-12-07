use std::backtrace::Backtrace;
use std::borrow::Cow;

use opentelemetry::global::BoxedTracer;
use opentelemetry::trace::{SpanKind, Status, TraceContextExt, Tracer};
use opentelemetry::{Context, KeyValue, global};
use opentelemetry_appender_tracing::layer::OpenTelemetryTracingBridge;
use opentelemetry_otlp::{LogExporter, MetricExporter, SpanExporter};
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::logs::SdkLoggerProvider;
use opentelemetry_sdk::metrics::SdkMeterProvider;
use opentelemetry_sdk::propagation::TraceContextPropagator;
use opentelemetry_sdk::trace::SdkTracerProvider;
use opentelemetry_semantic_conventions::SCHEMA_URL;
use opentelemetry_semantic_conventions::attribute::{DEPLOYMENT_ENVIRONMENT_NAME, SERVICE_VERSION};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, Layer};

use crate::config::OTEL_CONFIG;

pub use global::tracer;

pub struct TracingGuard {
    logger_provider: SdkLoggerProvider,
    meter_provider: SdkMeterProvider,
    tracer_provider: SdkTracerProvider,
}

impl TracingGuard {
    pub fn shutdown(self) {
        for (signal, result) in [
            ("logger", self.logger_provider.shutdown()),
            ("meter", self.meter_provider.shutdown()),
            ("tracer", self.tracer_provider.shutdown()),
        ] {
            if let Err(error) = result {
                eprintln!("Could not shutdown OpenTelemetry {signal} provider: {error:?}");
            }
        }
    }
}

pub struct ConsumerSpan {
    context: Context,
}

impl ConsumerSpan {
    pub fn start<T>(tracer: BoxedTracer, span_name: T) -> Self
    where
        T: Into<Cow<'static, str>>,
    {
        let span = tracer
            .span_builder(span_name)
            .with_kind(SpanKind::Consumer)
            .start_with_context(&tracer, &Context::new());

        Self {
            context: Context::new().with_span(span),
        }
    }

    pub fn in_context<R>(&self, callback: impl FnOnce() -> R) -> R {
        let _guard = self.context.clone().attach();

        callback()
    }

    pub fn end(&self) {
        self.context.span().end();
    }
}

pub fn start_tracing_subscriber(service_name: &'static str) -> TracingGuard {
    let otel_resource = Resource::builder()
        .with_service_name(service_name)
        .with_schema_url(
            [
                KeyValue::new(SERVICE_VERSION, env!("CARGO_PKG_VERSION")),
                KeyValue::new(
                    DEPLOYMENT_ENVIRONMENT_NAME,
                    if cfg!(debug_assertions) {
                        "development"
                    } else {
                        "production"
                    },
                ),
            ],
            SCHEMA_URL,
        )
        .build();

    let mut logger_provider_builder = SdkLoggerProvider::builder().with_resource(otel_resource.clone());
    let mut meter_provider_builder = SdkMeterProvider::builder().with_resource(otel_resource.clone());
    let mut tracer_provider_builder = SdkTracerProvider::builder().with_resource(otel_resource);

    if OTEL_CONFIG.exporter_otlp_enable {
        match LogExporter::builder().with_http().build() {
            Ok(log_exporter) => {
                logger_provider_builder = logger_provider_builder.with_batch_exporter(log_exporter);
            }
            Err(error) => {
                eprintln!("Could not build OpenTelemetry log exporter: {error:?}");
            }
        }

        match MetricExporter::builder().with_http().build() {
            Ok(metric_exporter) => {
                meter_provider_builder = meter_provider_builder.with_periodic_exporter(metric_exporter);
            }
            Err(error) => {
                eprintln!("Could not build OpenTelemetry metric exporter: {error:?}");
            }
        }

        match SpanExporter::builder().with_http().build() {
            Ok(span_exporter) => {
                tracer_provider_builder = tracer_provider_builder.with_batch_exporter(span_exporter);
            }
            Err(error) => {
                eprintln!("Could not build OpenTelemetry span exporter: {error:?}");
            }
        }
    }

    let logger_provider = logger_provider_builder.build();
    let meter_provider = meter_provider_builder.build();
    let tracer_provider = tracer_provider_builder.build();

    let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    let otel_layer = OpenTelemetryTracingBridge::new(&logger_provider).with_filter(env_filter.clone());
    let fmt_layer = tracing_subscriber::fmt::layer().with_filter(env_filter);

    tracing_subscriber::registry().with(otel_layer).with(fmt_layer).init();

    global::set_meter_provider(meter_provider.clone());
    global::set_tracer_provider(tracer_provider.clone());
    global::set_text_map_propagator(TraceContextPropagator::new());

    record_panics_on_the_active_span();

    TracingGuard {
        logger_provider,
        meter_provider,
        tracer_provider,
    }
}

pub fn record_exception(exception_type: &str, message: &str, stacktrace: &Backtrace) {
    let cx = Context::current();
    let span = cx.span();

    span.add_event(
        "exception",
        vec![
            KeyValue::new("exception.type", exception_type.to_owned()),
            KeyValue::new("exception.message", message.to_owned()),
            KeyValue::new("exception.stacktrace", stacktrace.to_string()),
        ],
    );
    span.set_status(Status::error(message.to_owned()));
}

fn record_panics_on_the_active_span() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let message = info.payload_as_str().unwrap_or("panic");
        record_exception("panic", message, &Backtrace::force_capture());
        default_hook(info);
    }));
}
