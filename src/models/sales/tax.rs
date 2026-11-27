use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaxComponent {
    pub rate_id: String,
    #[serde(deserialize_with = "crate::models::common::deserialize_decimal")]
    pub total_tax: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaxSummary {
    pub id: String,
    #[serde(deserialize_with = "crate::models::common::deserialize_decimal")]
    pub tax: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tax {
    pub id: String,
    #[serde(deserialize_with = "crate::models::common::deserialize_decimal")]
    pub amount: Decimal,
    #[serde(deserialize_with = "crate::models::common::deserialize_decimal")]
    pub total: Decimal,
}
