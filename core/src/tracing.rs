use opentelemetry::trace::TracerProvider as _;
use opentelemetry::{KeyValue, global};
use opentelemetry_otlp::tonic_types::transport::ClientTlsConfig;
use opentelemetry_otlp::{MetricExporter, SpanExporter, WithTonicConfig};
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::metrics::SdkMeterProvider;
use opentelemetry_sdk::trace::SdkTracerProvider;
use opentelemetry_semantic_conventions::SCHEMA_URL;
use opentelemetry_semantic_conventions::attribute::{DEPLOYMENT_ENVIRONMENT_NAME, SERVICE_VERSION};
use tracing_opentelemetry::{MetricsLayer, OpenTelemetryLayer};
use tracing_subscriber::filter::filter_fn;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, Layer};

pub struct TracingGuard {
    meter_provider: SdkMeterProvider,
    tracer_provider: SdkTracerProvider,
}

impl Drop for TracingGuard {
    fn drop(&mut self) {
        if let Err(error) = self.tracer_provider.shutdown() {
            eprintln!("Could not shutdown OpenTelemetry tracer provider: {error:?}");
        }
        if let Err(error) = self.meter_provider.shutdown() {
            eprintln!("Could not shutdown OpenTelemetry meter provider: {error:?}");
        }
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

    let mut meter_provider_builder = SdkMeterProvider::builder().with_resource(otel_resource.clone());
    let mut tracer_provider_builder = SdkTracerProvider::builder().with_resource(otel_resource);

    let tls_config = ClientTlsConfig::new().with_enabled_roots();

    match MetricExporter::builder()
        .with_tonic()
        .with_tls_config(tls_config.clone())
        .build()
    {
        Ok(metric_exporter) => {
            meter_provider_builder = meter_provider_builder.with_periodic_exporter(metric_exporter);
        }
        Err(error) => {
            eprintln!("Could not build OpenTelemetry Metric exporter: {error:?}");
        }
    }

    match SpanExporter::builder().with_tonic().with_tls_config(tls_config).build() {
        Ok(span_exporter) => {
            tracer_provider_builder = tracer_provider_builder.with_batch_exporter(span_exporter);
        }
        Err(error) => {
            eprintln!("Could not build OpenTelemetry Span exporter: {error:?}");
        }
    }

    let meter_provider = meter_provider_builder.build();
    let tracer_provider = tracer_provider_builder.build();
    let tracer = tracer_provider.tracer(service_name);

    let env_filter = EnvFilter::from_default_env();

    let fmt_layer = tracing_subscriber::fmt::layer().with_filter(env_filter.clone());
    let metrics_layer = MetricsLayer::new(meter_provider.clone());
    let otel_layer = OpenTelemetryLayer::new(tracer).with_filter(filter_fn(|metadata| {
        !(metadata.is_span() && metadata.target().starts_with("h2"))
    }));

    global::set_meter_provider(meter_provider.clone());
    global::set_tracer_provider(tracer_provider.clone());
    tracing_subscriber::registry()
        .with(fmt_layer)
        .with(metrics_layer)
        .with(otel_layer)
        .init();

    TracingGuard {
        meter_provider,
        tracer_provider,
    }
}
