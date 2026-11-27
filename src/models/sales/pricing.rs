use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pricing {
    #[serde(deserialize_with = "crate::models::common::deserialize_decimal")]
    pub cost: Decimal,
    #[serde(deserialize_with = "crate::models::common::deserialize_decimal")]
    pub cost_total: Decimal,

    #[serde(deserialize_with = "crate::models::common::deserialize_decimal")]
    pub discount: Decimal,
    #[serde(deserialize_with = "crate::models::common::deserialize_decimal")]
    pub discount_total: Decimal,

    #[serde(deserialize_with = "crate::models::common::deserialize_decimal")]
    pub loyalty_amount: Decimal,
    #[serde(deserialize_with = "crate::models::common::deserialize_decimal")]
    pub loyalty_amount_total: Decimal,

    #[serde(deserialize_with = "crate::models::common::deserialize_decimal")]
    pub price: Decimal,

    #[serde(deserialize_with = "crate::models::common::deserialize_decimal")]
    pub total: Decimal,
}
