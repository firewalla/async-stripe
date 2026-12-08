//! Values Stripe added after this crate's API snapshot must not fail the whole object.

use serde_json::json;

#[test]
fn payment_method_of_unknown_type() {
    let pm: stripe::PaymentMethod = serde_json::from_value(json!({
        "id": "pm_123",
        "object": "payment_method",
        "billing_details": {},
        "cashapp": { "buyer_id": "b", "cashtag": "$c" },
        "created": 1,
        "livemode": false,
        "metadata": {},
        "type": "cashapp"
    }))
    .unwrap();
    assert_eq!(pm.type_, stripe::PaymentMethodType::Unknown);
    assert_eq!(pm.type_.as_str(), "unknown");
}

#[test]
fn refund_of_non_card_charge() {
    let refund: stripe::Refund = serde_json::from_value(json!({
        "id": "pyr_123",
        "object": "refund",
        "amount": 100,
        "charge": "py_123",
        "created": 1,
        "currency": "usd",
        "metadata": {},
        "status": "succeeded"
    }))
    .unwrap();
    assert_eq!(refund.id.as_str(), "pyr_123");
}

#[test]
#[cfg(feature = "billing")]
fn tax_id_of_unknown_type() {
    let invoice_tax_id: stripe::InvoicesResourceInvoiceTaxId =
        serde_json::from_value(json!({ "type": "ke_pin", "value": "P0" })).unwrap();
    assert_eq!(invoice_tax_id.type_.as_str(), "unknown");

    let tax_id: stripe::TaxId = serde_json::from_value(json!({
        "id": "txi_123",
        "object": "tax_id",
        "type": "ke_pin",
        "value": "P0"
    }))
    .unwrap();
    assert_eq!(tax_id.type_.map(|t| t.as_str()), Some("unknown"));
}

#[test]
#[cfg(feature = "checkout")]
fn checkout_tax_id_of_unknown_type() {
    let tax_id: stripe::PaymentPagesCheckoutSessionTaxId =
        serde_json::from_value(json!({ "type": "ke_pin", "value": "P0" })).unwrap();
    assert_eq!(tax_id.type_.as_str(), "unknown");
}

#[test]
#[cfg(feature = "billing")]
fn payment_settings_with_unknown_payment_method_type() {
    let sub: stripe::SubscriptionsResourcePaymentSettings =
        serde_json::from_value(json!({ "payment_method_types": ["card", "cashapp"] })).unwrap();
    let types: Vec<&str> = sub.payment_method_types.unwrap().iter().map(|t| t.as_str()).collect();
    assert_eq!(types, ["card", "unknown"]);

    let invoice: stripe::InvoicesPaymentSettings =
        serde_json::from_value(json!({ "payment_method_types": ["cashapp"] })).unwrap();
    assert_eq!(invoice.payment_method_types.unwrap()[0].as_str(), "unknown");
}
