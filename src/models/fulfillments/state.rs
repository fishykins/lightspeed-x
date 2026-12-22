use serde::{Deserialize, Serialize};

use crate::LsError;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub enum FulfillmentState {
    Open,
    Started,
    Picked,
    Packed,
    Fulfilled,
}

impl std::fmt::Display for FulfillmentState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let state = match self {
            Self::Open => "OPEN",
            Self::Started => "STARTED",
            Self::Picked => "PICKED",
            Self::Packed => "PACKED",
            Self::Fulfilled => "FULFILLED",
        };

        write!(f, "{state}")
    }
}

impl std::str::FromStr for FulfillmentState {
    type Err = LsError;

    fn from_str(state: &str) -> Result<Self, Self::Err> {
        match state.to_lowercase().as_str() {
            "open" => Ok(Self::Open),
            "started" => Ok(Self::Started),
            "picked" => Ok(Self::Picked),
            "packed" => Ok(Self::Packed),
            "fulfilled" => Ok(Self::Fulfilled),

            _ => Err(LsError::OAuth(format!("Unknown state '{state}'"))),
        }
    }
}
