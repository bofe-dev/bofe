use std::net::IpAddr;

use serde::Serialize;
use url::Url;
use uuid::Uuid;

use crate::enums::CountryCode;

#[derive(Serialize)]
pub struct PolarCheckoutSessionParams<M = ()>
where
    M: Serialize,
{
    /// List of product IDs available to select at that checkout. The first one will be selected by default.
    pub products: Vec<Uuid>,
    /// ID of the customer in your system. If a matching customer exists on Polar, the resulting order will be linked to this customer. Otherwise, a new customer will be created with this external ID set.
    pub external_customer_id: Uuid,
    /// Name of the customer.
    pub customer_name: String,
    /// Email address of the customer.
    pub customer_email: String,
    pub customer_ip_address: IpAddr,
    pub customer_billing_name: String,
    /// Billing address of the customer.
    pub customer_billing_address: PolarCustomerBillingAddressParams,
    /// Key-value object allowing you to store additional information.
    pub metadata: M,
    /// Whether to require the customer to fill their full billing address, instead of just the country. Customers in the US will always be required to fill their full address, regardless of this setting.
    pub require_billing_address: bool,
    ///URL where the customer will be redirected after a successful payment.You can add the `checkout_id={CHECKOUT_ID}` query parameter to retrieve the checkout session id.
    pub success_url: Url,
}

#[derive(Serialize)]
pub struct PolarCustomerBillingAddressParams {
    /// Examples: `"US"` `"SE"` `"FR"`
    pub country: CountryCode,
    pub line1: Option<String>,
    pub line2: Option<String>,
    pub postal_code: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
}

#[derive(Serialize)]
pub struct PolarEventParams<M>
where
    M: Serialize,
{
    /// The name of the event.
    pub name: String,
    /// ID of the customer in your system associated with the event.
    pub external_customer_id: Uuid,
    /// Key-value object allowing you to store additional information.
    pub metadata: M,
}

#[derive(Serialize)]
pub struct PolarSubscriptionParams {
    /// Cancel an active subscription once the current period ends.
    ///
    /// Or uncancel a subscription currently set to be revoked at period end.
    pub cancel_at_period_end: bool,
}
