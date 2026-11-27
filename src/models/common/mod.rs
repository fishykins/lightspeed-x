mod id;
mod response;
mod time;
mod version;

pub use id::IdReference;
pub use response::{ListResponse, ObjectResponse};
use rust_decimal::Decimal;
use serde::{Deserialize, Deserializer, de::Error};
pub use time::{deserialize_lightspeed_datetime, deserialize_optional_lightspeed_datetime};
pub use version::VersionRange;

pub fn null_bool_is_false<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: Deserializer<'de>,
{
    Ok(Option::<bool>::deserialize(deserializer)?.unwrap_or(false))
}

pub fn deserialize_decimal<'de, D>(deserializer: D) -> Result<Decimal, D::Error>
where
    D: Deserializer<'de>,
{
    let value = DecimalInput::deserialize(deserializer)?;
    parse_decimal(&value.as_str()).map_err(D::Error::custom)
}

pub fn deserialize_optional_decimal<'de, D>(deserializer: D) -> Result<Option<Decimal>, D::Error>
where
    D: Deserializer<'de>,
{
    Option::<DecimalInput>::deserialize(deserializer)?
        .map(|value| parse_decimal(&value.as_str()).map_err(D::Error::custom))
        .transpose()
}

#[derive(Deserialize)]
#[serde(untagged)]
enum DecimalInput {
    Number(serde_json::Number),
    String(String),
}

impl DecimalInput {
    fn as_str(&self) -> String {
        match self {
            Self::Number(number) => number.to_string(),
            Self::String(value) => value.clone(),
        }
    }
}

fn parse_decimal(value: &str) -> Result<Decimal, rust_decimal::Error> {
    value
        .parse()
        .or_else(|_| Decimal::from_scientific(value))
}
