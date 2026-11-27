use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Taken from the payload of Sales webhook- when doing customer webhook check this is the same!
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebhookCustomer {
    #[serde(deserialize_with = "crate::models::common::deserialize_decimal")]
    pub balance: Decimal,

    pub company_name: Option<String>,

    pub contact_first_name: Option<String>,
    pub contact_last_name: Option<String>,

    pub created_at: DateTime<Utc>,

    pub custom_field_1: Option<String>,
    pub custom_field_2: Option<String>,
    pub custom_field_3: Option<String>,
    pub custom_field_4: Option<String>,

    pub customer_code: String,

    pub customer_group_id: Uuid,

    pub date_of_birth: Option<String>,

    pub deleted_at: Option<DateTime<Utc>>,

    pub do_not_email: bool,

    pub email: Option<String>,

    pub enable_loyalty: bool,

    pub fax: Option<String>,

    pub first_name: Option<String>,

    pub id: Uuid,

    pub last_name: Option<String>,

    #[serde(deserialize_with = "crate::models::common::deserialize_decimal")]
    pub loyalty_balance: Decimal,

    pub mobile: Option<String>,

    pub note: Option<String>,

    pub phone: Option<String>,

    pub sex: Option<String>,

    pub updated_at: DateTime<Utc>,

    #[serde(deserialize_with = "crate::models::common::deserialize_decimal")]
    pub year_to_date: Decimal,

    pub contact: WebhookContact,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebhookContact {
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub company_name: Option<String>,
    pub phone: Option<String>,
    pub mobile: Option<String>,
    pub fax: Option<String>,
    pub email: Option<String>,
    pub twitter: Option<String>,
    pub website: Option<String>,
    pub physical_address1: Option<String>,
    pub physical_address2: Option<String>,
    pub physical_suburb: Option<String>,
    pub physical_city: Option<String>,
    pub physical_postcode: Option<String>,
    pub physical_state: Option<String>,
    pub physical_country_id: Option<String>,
    pub postal_address1: Option<String>,
    pub postal_address2: Option<String>,
    pub postal_suburb: Option<String>,
    pub postal_city: Option<String>,
    pub postal_postcode: Option<String>,
    pub postal_state: Option<String>,
    pub postal_country_id: Option<String>,
}
