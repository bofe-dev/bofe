use std::sync::LazyLock;

use base64::Engine;
use regex::Regex;
use reqwest::header::HeaderMap;
use reqwest::{Client, Method};
use serde::Serialize;
use serde::de::DeserializeOwned;
use standardwebhooks::Webhook;
use uuid::Uuid;

use crate::config::POLAR_CONFIG;
use crate::models::{PolarCheckoutSession, PolarSubscription, PolarWebhookEvent};
use crate::params::{PolarCheckoutSessionParams, PolarEventParams, PolarSubscriptionParams};

static POLAR_REQUEST_CLIENT: LazyLock<Client> = LazyLock::new(Client::new);
static REGEX_QUERY_ARRAY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[[0-9]+\]").unwrap());
static POLAR_WEBHOOK: LazyLock<Webhook> = LazyLock::new(|| {
    Webhook::new(&base64::engine::general_purpose::STANDARD.encode(&POLAR_CONFIG.webhook_secret))
        .expect("Invalid Polar webhook secret")
});

async fn send_polar_request<Q, J, T>(
    method: Method,
    path: &str,
    query_params: Option<&Q>,
    json_params: Option<&J>,
) -> anyhow::Result<T>
where
    Q: Serialize,
    J: Serialize,
    T: DeserializeOwned,
{
    let mut request_url = POLAR_CONFIG.base_url.join(path)?;

    if let Some(query) = query_params
        && let Ok(query) = serde_qs::to_string(query)
    {
        let query = REGEX_QUERY_ARRAY.replace_all(&query, "");

        request_url.set_query(Some(&query));
    }

    let mut request_builder = POLAR_REQUEST_CLIENT
        .request(method, request_url)
        .bearer_auth(&POLAR_CONFIG.access_token);

    if let Some(json) = json_params {
        request_builder = request_builder.json(json);
    }

    Ok(request_builder.send().await?.error_for_status()?.json().await?)
}

async fn send_polar_get_request<T>(path: &str) -> anyhow::Result<T>
where
    T: DeserializeOwned,
{
    send_polar_request(Method::GET, path, None::<&()>, None::<&()>).await
}

pub async fn send_polar_get_request_with_params<P, T>(path: &str, params: &P) -> anyhow::Result<T>
where
    P: Serialize,
    T: DeserializeOwned,
{
    send_polar_request(Method::GET, path, Some(params), None::<&()>).await
}

async fn send_polar_post_request<P, T>(path: &str, params: &P) -> anyhow::Result<T>
where
    P: Serialize,
    T: DeserializeOwned,
{
    send_polar_request(Method::POST, path, None::<&()>, Some(params)).await
}

async fn send_polar_patch_request<P, T>(path: &str, params: &P) -> anyhow::Result<T>
where
    P: Serialize,
    T: DeserializeOwned,
{
    send_polar_request(Method::PATCH, path, None::<&()>, Some(params)).await
}

/// **Create a checkout session.**
///
/// Scopes: `checkouts:write`
///
/// Reference: <https://docs.polar.sh/api-reference/checkouts/create-session>
pub async fn create_polar_checkout_session<M>(
    params: PolarCheckoutSessionParams<M>,
) -> anyhow::Result<PolarCheckoutSession>
where
    M: Serialize,
{
    send_polar_post_request("checkouts", &params).await
}

/// **Get a checkout session by ID.**
///
/// Scopes: `checkouts:read` `checkouts:write`
///
/// Reference: <https://docs.polar.sh/api-reference/checkouts/get-session>
pub async fn get_polar_checkout_session(id: Uuid) -> anyhow::Result<PolarCheckoutSession> {
    send_polar_get_request(&format!("checkouts/{id}")).await
}

pub async fn handle_polar_webhook_event(payload: &[u8], headers: &HeaderMap) -> anyhow::Result<PolarWebhookEvent> {
    POLAR_WEBHOOK.verify(payload, headers)?;

    Ok(serde_json::from_slice(payload)?)
}

/// **Ingest batch of events.**
///
/// Scopes: `events:write`
///
/// Reference: <https://docs.polar.sh/api-reference/events/ingest>
pub async fn ingest_polar_events<M>(events: Vec<PolarEventParams<M>>) -> anyhow::Result<serde_json::Value>
where
    M: Serialize,
{
    send_polar_post_request("events/ingest", &serde_json::json!({ "events": events })).await
}

/// **Update a subscription.**
///
/// Scopes: `subscriptions:write`
///
/// Reference: <https://docs.polar.sh/api-reference/subscriptions/update>
pub async fn update_polar_subscription(id: Uuid, params: PolarSubscriptionParams) -> anyhow::Result<PolarSubscription> {
    send_polar_patch_request(&format!("subscriptions/{id}"), &params).await
}
