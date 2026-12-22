use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    LsError,
    models::fulfillments::{FulfillmentLineItem, FulfillmentState},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fulfillment {
    pub created_at: DateTime<Utc>,
    pub id: String,
    pub line_items: Vec<FulfillmentLineItem>,
    pub note: String,
    pub outlet_id: Uuid,
    pub sale_id: Uuid,
    pub shipping_address_id: Option<String>,
    pub state: FulfillmentState,
    #[serde(rename = "type")]
    pub fulfillment_type: FulfillmentType,
    pub updated_at: DateTime<Utc>,
    pub user_ids: Vec<Uuid>,
    pub version: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub enum FulfillmentType {
    Pickup,
    Dispatch,
    Service,
}

impl std::fmt::Display for FulfillmentType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let state = match self {
            Self::Pickup => "PICKUP",
            Self::Dispatch => "DISPATCH",
            Self::Service => "SERVICE",
        };

        write!(f, "{state}")
    }
}

impl std::str::FromStr for FulfillmentType {
    type Err = LsError;

    fn from_str(state: &str) -> Result<Self, Self::Err> {
        match state.to_lowercase().as_str() {
            "pickup" => Ok(Self::Pickup),
            "dispatch" => Ok(Self::Dispatch),
            "service" => Ok(Self::Service),

            _ => Err(LsError::OAuth(format!(
                "Unknown fulfillment type '{state}'"
            ))),
        }
    }
}
