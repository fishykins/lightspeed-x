use super::product::{ProductType, VariantOption};
use crate::models::products::{Product, WebhookProduct};
use chrono::{DateTime, Utc};

impl From<WebhookProduct> for Product {
    fn from(p: WebhookProduct) -> Self {
        let price = p
            .price_book_entries
            .iter()
            .find(|entry| entry.price_type.eq_ignore_ascii_case("base"))
            .or_else(|| p.price_book_entries.first())
            .and_then(|entry| entry.price.to_string().parse::<f64>().ok());
        let brand_id = Some(p.brand.id.to_string());
        let product_type_id = Some(p.product_type.id.to_string());
        let supplier_id = p.supplier.as_ref().map(|supplier| supplier.id.to_string());
        let supplier_code = p.supplier.as_ref().map(|_| p.sku.clone());
        let brand = Some(crate::models::products::Brand {
            id: p.brand.id,
            name: p.brand.name.clone(),
            version: 0,
            deleted_at: p.deleted_at.clone(),
        });
        let supplier = p
            .supplier
            .as_ref()
            .map(|supplier| crate::models::products::Supplier {
                id: Some(supplier.id),
                name: Some(supplier.name.clone()),
                description: Some(supplier.description.clone()),
                source: Some(supplier.source.clone()),
                version: None,
            });
        Self {
            id: p.id,
            sku: p.sku,
            handle: p.handle,
            variant_parent_id: p.variant_parent_id,
            name: p.name.clone(),
            variant_name: p.name,
            active: p.active,
            is_active: p.active,
            has_inventory: !p.inventory.is_empty(),
            has_variants: !p.variant_options.is_empty(),
            is_composite: false,
            price_excluding_tax: price,
            price_including_tax: None,
            supply_price: p.supply_price.to_string().parse::<f64>().ok(),
            supplier_code,
            supplier_id,
            brand_id,
            product_type_id,
            button_order: p
                .button_order
                .unwrap_or_default()
                .try_into()
                .unwrap_or_default(),
            description: Some(p.description),
            source: p.source.unwrap_or_default(),
            image_thumbnail_url: None,
            image_url: None,
            created_at: DateTime::<Utc>::UNIX_EPOCH,
            updated_at: DateTime::<Utc>::UNIX_EPOCH,
            version: p.version,
            brand,
            supplier,
            dimensions_unit: None,
            width: None,
            length: None,
            height: None,
            weight: None,
            weight_unit: None,
            categories: p
                .categories
                .into_iter()
                .map(|category| crate::models::products::Category {
                    id: category.id,
                    name: category.name,
                    version: 0,
                })
                .collect(),
            images: Vec::new(),
            attributes: Vec::new(),
            product_codes: Vec::new(),
            product_suppliers: Vec::new(),
            variant_options: p
                .variant_options
                .into_iter()
                .map(|option| VariantOption {
                    id: option.id.to_string(),
                    name: option.name,
                    value: option.value,
                })
                .collect(),
            tag_ids: Vec::new(),
            product_type: Some(ProductType {
                id: p.product_type.id.to_string(),
                name: p.product_type.name,
                version: 0,
            }),
        }
    }
}
