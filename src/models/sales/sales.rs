use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Deserializer, Serialize};

use crate::models::{
    common::IdReference,
    sales::{LineItem, Payment, SaleAdjustment, TaxSummary, payment::ExternalApplication},
};

#[derive(Debug, Deserialize, Serialize)]
pub struct Sale {
    pub id: String,

    #[serde(rename = "_metadata")]
    pub metadata: SaleMetadata,

    pub created_at: DateTime<Utc>,

    pub updated_at: DateTime<Utc>,

    pub deleted_at: Option<DateTime<Utc>>,

    pub date: DateTime<Utc>,

    pub state: SaleState,

    pub customer_id: Option<String>,

    pub invoice_number: Option<String>,

    pub receipt_number: Option<String>,

    pub short_code: Option<String>,

    pub note: Option<String>,

    pub attributes: Vec<String>,

    pub adjustments: Vec<SaleAdjustment>,

    //pub ecom_custom_charges: Vec<EcommerceCharge>,
    pub line_items: Vec<LineItem>,

    pub payments: Vec<Payment>,

    pub taxes: Vec<TaxSummary>,

    pub totals: Option<SaleTotals>,

    #[serde(deserialize_with = "opt_string_or_sale_source")]
    pub source: Option<SaleSource>,

    #[serde(rename = "return")]
    pub return_info: Option<SaleReturn>,

    pub external_applications: Vec<ExternalApplication>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaleTotals {
    #[serde(deserialize_with = "crate::models::common::deserialize_decimal")]
    pub loyalty: Decimal,

    #[serde(deserialize_with = "crate::models::common::deserialize_decimal")]
    pub price: Decimal,

    #[serde(deserialize_with = "crate::models::common::deserialize_decimal")]
    pub price_incl_tax: Decimal,

    #[serde(deserialize_with = "crate::models::common::deserialize_decimal")]
    pub surcharge: Decimal,

    #[serde(deserialize_with = "crate::models::common::deserialize_decimal")]
    pub tax: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaleReturn {
    pub is_return: bool,

    pub original_sale_id: Option<String>,

    pub return_sale_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaleMetadata {
    pub complete_open_sequence_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::models::common::null_bool_is_false"
    )]
    pub has_unsynced_on_account_payments: bool,

    pub version: u64,

    pub xero_reference: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaleSource {
    #[serde(default)]
    pub id: Option<String>,

    #[serde(default)]
    pub outlet_id: Option<String>,

    #[serde(default)]
    pub register_id: Option<String>,

    #[serde(rename = "type")]
    pub source_type: String,

    pub author: Option<IdReference>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SaleState {
    #[serde(rename = "closed")]
    Closed,

    #[serde(rename = "DISPATCHED_CLOSED")]
    DispatchedClosed,

    #[serde(rename = "voided")]
    Voided,

    #[serde(rename = "ONACCOUNT")]
    OnAccount,

    #[serde(rename = "ONACCOUNT_CLOSED")]
    OnAccountClosed,

    #[serde(rename = "pending")]
    Pending,

    #[serde(rename = "AWAITING_DISPATCH")]
    AwaitingDispatch,

    #[serde(rename = "parked")]
    Parked,

    #[serde(rename = "PICKED_UP_CLOSED")]
    PickedUpClosed,

    #[serde(rename = "SAVED")]
    Saved,

    #[serde(rename = "AWAITING_PICKUP")]
    AwaitingPickup,

    #[serde(untagged)]
    Other(String),
}

#[derive(Deserialize)]
#[serde(untagged)]
enum SaleSourceRepr {
    Short(String),
    Full(SaleSource),
}

fn opt_string_or_sale_source<'de, D>(deserializer: D) -> Result<Option<SaleSource>, D::Error>
where
    D: Deserializer<'de>,
{
    let repr = Option::<SaleSourceRepr>::deserialize(deserializer)?;

    Ok(repr.map(|repr| match repr {
        SaleSourceRepr::Full(source) => source,
        SaleSourceRepr::Short(source_type) => SaleSource {
            id: None,
            outlet_id: None,
            register_id: None,
            source_type,
            author: None,
        },
    }))
}
