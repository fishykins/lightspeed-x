use serde_json::{Map, Value};

use crate::models::products::Product;

pub struct Payload {
    inner: Map<String, Value>,
}

impl Payload {
    pub fn new() -> Self {
        Self { inner: Map::new() }
    }

    pub fn insert<T: serde::Serialize>(mut self, key: impl Into<String>, value: T) -> Self {
        self.inner
            .insert(key.into(), serde_json::to_value(value).unwrap());
        self
    }

    pub fn insert_option<T: serde::Serialize>(
        self,
        key: impl Into<String>,
        value: Option<T>,
    ) -> Self {
        if let Some(value) = value {
            return self.insert(key, value);
        }
        self
    }

    pub fn build(self) -> Value {
        Value::Object(self.inner)
    }
}

impl From<&Product> for Payload {
    fn from(product: &Product) -> Self {
        let mut p = Payload::new()
            .insert("name", product.name.clone())
            .insert("sku", product.sku.clone())
            .insert("is_active", product.is_active)
            .insert_option("description", product.description.clone())
            .insert_option("brand_id", product.brand_id.clone())
            .insert_option("price_including_tax", product.price_including_tax)
            .insert_option("supply_price", product.supply_price);
        //p.insert_option("procuct_category_id", )

        if let Some(supplier) = &product.supplier {
            p = p.insert("supplier_id", supplier.id.clone());
        }

        p
    }
}
