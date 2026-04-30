use axum::http::{HeaderValue, Request, Response};
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use tower::{Layer, Service};

// Headers that leak server technology, timing, or identity — all stripped per Article II.
const STRIP_REQUEST_HEADERS: &[&str] = &[
    "x-forwarded-for",
    "x-real-ip",
    "x-forwarded-host",
    "x-forwarded-proto",
    "via",
    "forwarded",
];

const STRIP_RESPONSE_HEADERS: &[&str] = &[
    "server",
    "x-powered-by",
    "x-aspnet-version",
    "x-aspnetmvc-version",
    "x-generator",
    "x-frame-options",  // replaced by sovereign CSP
];

/// Zero-Trace middleware — strips tracking headers from requests and responses.
/// Adds Zero-Trace sovereignty headers on every response (Article II compliance).
#[derive(Clone)]
pub struct ZeroTraceLayer;

impl ZeroTraceLayer {
    pub fn new() -> Self { Self }
}

impl Default for ZeroTraceLayer {
    fn default() -> Self { Self::new() }
}

impl<S> Layer<S> for ZeroTraceLayer {
    type Service = ZeroTraceService<S>;
    fn layer(&self, inner: S) -> Self::Service {
        ZeroTraceService { inner }
    }
}

#[derive(Clone)]
pub struct ZeroTraceService<S> {
    inner: S,
}

impl<S, ReqBody, ResBody> Service<Request<ReqBody>> for ZeroTraceService<S>
where
    S: Service<Request<ReqBody>, Response = Response<ResBody>>,
    S::Future: Future<Output = Result<Response<ResBody>, S::Error>> + Send + 'static,
{
    type Response = S::Response;
    type Error = S::Error;
    type Future = Pin<Box<dyn Future<Output = Result<Response<ResBody>, S::Error>> + Send>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, mut req: Request<ReqBody>) -> Self::Future {
        // Strip incoming tracking + identity-leaking headers
        {
            let headers = req.headers_mut();
            for h in STRIP_REQUEST_HEADERS {
                headers.remove(*h);
            }
        }

        let fut = self.inner.call(req);
        Box::pin(async move {
            let mut res = fut.await?;

            // Strip response headers that reveal server technology
            {
                let headers = res.headers_mut();
                for h in STRIP_RESPONSE_HEADERS {
                    headers.remove(*h);
                }

                // Add Zero-Trace sovereignty headers (Article II enforcement)
                headers.insert(
                    "x-zero-trace",
                    HeaderValue::from_static("enforced"),
                );
                headers.insert(
                    "x-sovereignty",
                    HeaderValue::from_static("AUTARCH-BSM-C-v7.0.0"),
                );
                headers.insert(
                    "cache-control",
                    HeaderValue::from_static("no-store, no-cache, must-revalidate"),
                );
            }

            Ok(res)
        })
    }
}
