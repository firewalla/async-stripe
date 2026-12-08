use std::num::ParseIntError;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::params::to_snakecase;

/// An error encountered when communicating with the Stripe API.
#[derive(Debug, Error)]
pub enum StripeError {
    #[error("error reported by stripe")]
    Stripe(#[from] RequestError),
    #[error("error serializing or deserializing a querystring: {0}")]
    QueryStringSerialize(#[from] serde_qs::Error),
    /// Displays only where parsing failed; the full serde error (which can quote response data)
    /// is in `Debug`.
    #[error("error serializing or deserializing a request: {}", json_error_position(.0))]
    JSONSerialize(#[from] serde_json::Error),
    #[error("attempted to access an unsupported version of the api")]
    UnsupportedVersion,
    #[error("error communicating with stripe: {0}")]
    ClientError(String),
    #[error("timeout communicating with stripe")]
    Timeout,
}

#[cfg(feature = "hyper")]
impl From<hyper::Error> for StripeError {
    fn from(err: hyper::Error) -> StripeError {
        StripeError::ClientError(err.to_string())
    }
}

impl From<http_types::Error> for StripeError {
    fn from(err: http_types::Error) -> StripeError {
        StripeError::ClientError(err.to_string())
    }
}

/// Category and position of a JSON error, e.g. "data error at line 1 column 577". Never serde's
/// message: it can quote a value from the response (customer data, secrets) into logs.
fn json_error_position(e: &serde_json::Error) -> String {
    let category = match e.classify() {
        serde_json::error::Category::Io => "io",
        serde_json::error::Category::Syntax => "syntax",
        serde_json::error::Category::Data => "data",
        serde_json::error::Category::Eof => "eof",
    };
    format!("{} error at line {} column {}", category, e.line(), e.column())
}

/// The list of possible values for a RequestError's type.
#[derive(Debug, PartialEq, Deserialize)]
pub enum ErrorType {
    #[serde(rename = "api_error")]
    Api,
    #[serde(rename = "api_connection_error")]
    Connection,
    #[serde(rename = "authentication_error")]
    Authentication,
    #[serde(rename = "card_error")]
    Card,
    #[serde(rename = "invalid_request_error")]
    InvalidRequest,
    #[serde(rename = "rate_limit_error")]
    RateLimit,
    #[serde(rename = "validation_error")]
    Validation,
    /// No type, or one this crate doesn't know (e.g. `idempotency_error`).
    #[serde(other)]
    Unknown,
}

impl Default for ErrorType {
    fn default() -> Self {
        ErrorType::Unknown
    }
}

impl std::fmt::Display for ErrorType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", to_snakecase(&format!("{:?}Error", self)))
    }
}

/// The list of possible values for a RequestError's code.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, PartialEq, Hash)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ErrorCode {
    AccountAlreadyExists,
    AccountCountryInvalidAddress,
    AccountInvalid,
    AccountNumberInvalid,
    AlipayUpgradeRequired,
    AmountTooLarge,
    AmountTooSmall,
    ApiKeyExpired,
    BalanceInsufficient,
    BankAccountExists,
    BankAccountUnusable,
    BankAccountUnverified,
    BitcoinUpgradeRequired,
    CardDeclined,
    ChargeAlreadyCaptured,
    ChargeAlreadyRefunded,
    ChargeDisputed,
    ChargeExpiredForCapture,
    CountryUnsupported,
    CouponExpired,
    CustomerMaxSubscriptions,
    EmailInvalid,
    ExpiredCard,
    IdempotencyKeyInUse,
    IncorrectAddress,
    IncorrectCvc,
    IncorrectNumber,
    IncorrectZip,
    InstantPayoutsUnsupported,
    InvalidCardType,
    InvalidChargeAmount,
    InvalidCvc,
    InvalidExpiryMonth,
    InvalidExpiryYear,
    InvalidNumber,
    InvalidSourceUsage,
    InvoiceNoCustomerLineItems,
    InvoiceNoSubscriptionLineItems,
    InvoiceNotEditable,
    InvoiceUpcomingNone,
    LivemodeMismatch,
    Missing,
    OrderCreationFailed,
    OrderRequiredSettings,
    OrderStatusInvalid,
    OrderUpstreamTimeout,
    OutOfInventory,
    ParameterInvalidEmpty,
    ParameterInvalidInteger,
    ParameterInvalidStringBlank,
    ParameterInvalidStringEmpty,
    ParameterMissing,
    ParameterUnknown,
    PaymentMethodUnactivated,
    PaymentIntentUnexpectedState,
    PayoutsNotAllowed,
    PlatformApiKeyExpired,
    PostalCodeInvalid,
    ProcessingError,
    ProductInactive,
    RateLimit,
    ResourceAlreadyExists,
    ResourceMissing,
    RoutingNumberInvalid,
    SecretKeyRequired,
    SepaUnsupportedAccount,
    ShippingCalculationFailed,
    SkuInactive,
    StateUnsupported,
    TaxIdInvalid,
    TaxesCalculationFailed,
    TestmodeChargesOnly,
    TlsVersionUnsupported,
    TokenAlreadyUsed,
    TokenInUse,
    TransfersNotAllowed,
    UpstreamOrderCreationFailed,
    UrlInvalid,
    // Out of alphabetical order on purpose: added variants go last to keep earlier indices.
    /// 429: another request or Stripe process is using the object; Stripe advises a retry.
    LockTimeout,
    /// A code this crate doesn't know; Stripe adds error codes over time.
    #[serde(other)]
    Unknown,
}

impl std::fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", to_snakecase(&format!("{:?}", self)))
    }
}

/// An error reported by stripe in a request's response.
///
/// For more details see <https://stripe.com/docs/api#errors>.
#[derive(Debug, Default, Deserialize, Error)]
#[error("{error_type} ({http_status}) with message: {message:?}")]
pub struct RequestError {
    /// The HTTP status in the response.
    #[serde(skip_deserializing)]
    pub http_status: u16,

    /// The type of error returned.
    #[serde(rename = "type")]
    pub error_type: ErrorType,

    /// A human-readable message providing more details about the error.
    /// For card errors, these messages can be shown to end users.
    #[serde(default)]
    pub message: Option<String>,

    /// For card errors, a value describing the kind of card error that occured.
    pub code: Option<ErrorCode>,

    /// For card errors resulting from a bank decline, a string indicating the
    /// bank's reason for the decline if they provide one.
    pub decline_code: Option<String>,

    /// The ID of the failed charge, if applicable.
    pub charge: Option<String>,
}

/// The structure of the json body when an error is included in
/// the response from Stripe.
#[derive(Deserialize)]
pub struct ErrorResponse {
    pub error: RequestError,
}

impl StripeError {
    /// The error a non-2xx response stands for: Stripe's error JSON gives `Stripe` with the
    /// status. Any other body (e.g. a proxy's HTML page) gives `ClientError` with the status and
    /// where parsing failed, not `Stripe`, so callers never read it as Stripe's own answer (a
    /// 404 as "object gone"), and nothing from the body, which may carry customer data.
    pub(crate) fn from_response(http_status: u16, body: &[u8]) -> StripeError {
        match serde_json::from_slice::<ErrorResponse>(body) {
            Ok(ErrorResponse { mut error }) => {
                error.http_status = http_status;
                StripeError::Stripe(error)
            }
            Err(e) => StripeError::ClientError(format!(
                "HTTP {} with an error body that is not a Stripe error ({})",
                http_status,
                json_error_position(&e)
            )),
        }
    }
}

/// An error encountered when communicating with the Stripe API webhooks.
#[derive(Debug, Error)]
pub enum WebhookError {
    #[error("invalid key length")]
    BadKey,
    #[error("error parsing timestamp")]
    BadHeader(#[from] ParseIntError),
    #[error("error comparing signatures")]
    BadSignature,
    #[error("error comparing timestamps - over tolerance")]
    BadTimestamp(i64),
    #[error("error parsing event object")]
    BadParse(#[from] serde_json::Error),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stripe_error(http_status: u16, body: &[u8]) -> RequestError {
        match StripeError::from_response(http_status, body) {
            StripeError::Stripe(e) => e,
            other => panic!("expected a Stripe error, got {:?}", other),
        }
    }

    #[test]
    fn lock_timeout_reply_keeps_status_and_code() {
        let body = br#"{"error":{"code":"lock_timeout","doc_url":"https://stripe.com/docs/error-codes/lock-timeout","message":"This object cannot be accessed right now because another API request or Stripe process is currently accessing it.","type":"invalid_request_error"}}"#;
        let e = stripe_error(429, body);
        assert_eq!(e.http_status, 429);
        assert_eq!(e.error_type, ErrorType::InvalidRequest);
        assert_eq!(e.code, Some(ErrorCode::LockTimeout));
        assert!(e.message.unwrap().starts_with("This object cannot be accessed"));
    }

    #[test]
    fn unknown_code_and_type_parse_as_unknown() {
        let body =
            br#"{"error":{"code":"some_future_code","message":"m","type":"idempotency_error"}}"#;
        let e = stripe_error(400, body);
        assert_eq!(e.http_status, 400);
        assert_eq!(e.error_type, ErrorType::Unknown);
        assert_eq!(e.code, Some(ErrorCode::Unknown));
        assert_eq!(e.message.as_deref(), Some("m"));
    }

    #[test]
    fn non_stripe_reply_is_a_client_error_without_the_body() {
        match StripeError::from_response(404, b"<html>secret-ish page</html>") {
            StripeError::ClientError(msg) => {
                assert!(msg.starts_with("HTTP 404 "), "{}", msg);
                assert!(!msg.contains("secret-ish"), "{}", msg);
            }
            other => panic!("expected a client error, got {:?}", other),
        }
        // serde quotes this string in its own message; it must not reach ours
        match StripeError::from_response(400, br#"{"error":"alice@example.com"}"#) {
            StripeError::ClientError(msg) => {
                assert_eq!(
                    msg,
                    "HTTP 400 with an error body that is not a Stripe error \
                     (data error at line 1 column 28)"
                );
            }
            other => panic!("expected a client error, got {:?}", other),
        }
    }

    #[test]
    fn deserialize_error_shows_position_not_data() {
        let serde_err = serde_json::from_str::<u8>(r#""alice@example.com""#).unwrap_err();
        assert!(serde_err.to_string().contains("alice"));
        let e = StripeError::from(serde_err);
        assert_eq!(
            e.to_string(),
            "error serializing or deserializing a request: data error at line 1 column 19"
        );
        assert!(format!("{:?}", e).contains("alice"));
    }
}
