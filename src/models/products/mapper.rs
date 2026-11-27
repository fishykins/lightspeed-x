use crate::models::products::{Product, WebhookProduct};

impl From<WebhookProduct> for Product {
    fn from(p: WebhookProduct) -> Self {
        Self {
            id: p.id,
            sku: p.sku,
            handle: p.handle,
            name: p.name.clone(),
            variant_name: p.name,
            active: p.active,
            is_active: p.active,
            has_inventory: !p.inventory.is_empty(),
            has_variants: !p.variant_options.is_empty(),
            is_composite: todo!(),
            price_excluding_tax: todo!(),
            price_including_tax: todo!(),
            supply_price: todo!(),
            supplier_code: todo!(),
            supplier_id: todo!(),
            brand_id: todo!(),
            product_type_id: todo!(),
            button_order: todo!(),
            description: todo!(),
            source: todo!(),
            image_thumbnail_url: todo!(),
            image_url: todo!(),
            created_at: todo!(),
            updated_at: todo!(),
            version: todo!(),
            brand: todo!(),
            supplier: todo!(),
            categories: todo!(),
            images: todo!(),
            attributes: todo!(),
            product_codes: todo!(),
            product_suppliers: todo!(),
            variant_options: todo!(),
            tag_ids: todo!(),
            product_type: todo!(),
        }
    }
}
