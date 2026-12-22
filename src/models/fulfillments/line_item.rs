use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FulfillmentLineItem {
    pub fulfilled_quantity: Option<i32>,
    pub packed_quantity: Option<i32>,
    pub picked_quantity: Option<i32>,
    pub product_id: Uuid,
    pub quantity: Option<f32>,
    pub sale_line_item_id: Uuid,
}
