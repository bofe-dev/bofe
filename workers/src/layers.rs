use std::future::Future;
use std::pin::Pin;
use std::task::{Context as TaskContext, Poll};

use apalis_core::layers::{Layer, Service};

pub struct ConsumerSpanLayer(String);

impl ConsumerSpanLayer {
    pub fn new(span_name: &str) -> Self {
        Self(span_name.to_owned())
    }
}

impl<S> Layer<S> for ConsumerSpanLayer {
    type Service = ConsumerSpanService<S>;

    fn layer(&self, inner: S) -> Self::Service {
        ConsumerSpanService {
            inner,
            span_name: self.0.clone(),
        }
    }
}

pub struct ConsumerSpanService<S> {
    inner: S,
    span_name: String,
}

impl<S, Request> Service<Request> for ConsumerSpanService<S>
where
    S: Service<Request>,
{
    type Response = S::Response;
    type Error = S::Error;
    type Future = ConsumerSpanFuture<S::Future>;

    fn poll_ready(&mut self, cx: &mut TaskContext<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, request: Request) -> Self::Future {
        let tracer = bofe_core::tracing::tracer("bofe-workers");
        let span = bofe_core::tracing::ConsumerSpan::start(tracer, self.span_name.clone());

        ConsumerSpanFuture {
            inner: Box::pin(self.inner.call(request)),
            span,
        }
    }
}

pub struct ConsumerSpanFuture<F> {
    inner: Pin<Box<F>>,
    span: bofe_core::tracing::ConsumerSpan,
}

impl<F> Future for ConsumerSpanFuture<F>
where
    F: Future,
{
    type Output = F::Output;

    fn poll(self: Pin<&mut Self>, cx: &mut TaskContext<'_>) -> Poll<Self::Output> {
        let ConsumerSpanFuture { inner, span } = self.get_mut();
        let result = span.in_context(|| inner.as_mut().poll(cx));

        if result.is_ready() {
            span.end();
        }

        result
    }
}
