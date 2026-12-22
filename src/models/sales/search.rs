use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::models::{
    common::{IdReference, deserialize_decimal, null_bool_is_false},
    sales::{
        Customization, LineItem, LineItemMetadata, Payment, Pricing, Promotion, Sale,
        SaleAdjustment, SaleMetadata, SaleReturn, SaleSource, SaleState, SaleTotals, TaxComponent,
        TaxSummary,
        line_item::{LineItemReturn, LineItemSurcharge, ProductReference},
        payment::{
            ExternalApplication, ExternalAttribute, PaymentMetadata, PaymentSource,
            PaymentSurcharge, PaymentType,
        },
    },
};

#[derive(Debug, Deserialize)]
pub struct SearchSale {
    id: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    deleted_at: Option<DateTime<Utc>>,
    sale_date: DateTime<Utc>,
    state: SaleState,
    user_id: Option<String>,
    customer_id: Option<String>,
    invoice_number: Option<String>,
    receipt_number: Option<String>,
    short_code: Option<String>,
    note: Option<String>,
    attributes: Vec<String>,
    adjustments: Vec<SaleAdjustment>,
    line_items: Vec<SearchLineItem>,
    payments: Vec<SearchPayment>,
    taxes: Vec<SearchTaxSummary>,
    external_applications: Vec<ExternalApplication>,

    // metadata
    complete_open_sequence_id: Option<String>,
    #[serde(default, deserialize_with = "null_bool_is_false")]
    has_unsynced_on_account_payments: bool,
    version: u64,

    // totals
    #[serde(deserialize_with = "deserialize_decimal")]
    total_price: Decimal,
    #[serde(deserialize_with = "deserialize_decimal")]
    total_price_incl: Decimal,
    #[serde(deserialize_with = "deserialize_decimal")]
    total_surcharge: Decimal,
    #[serde(deserialize_with = "deserialize_decimal")]
    total_tax: Decimal,

    // source
    source: Option<String>,
    source_id: Option<String>,
    outlet_id: Option<String>,
    register_id: Option<String>,

    // returns
    return_for: Option<String>,
    return_ids: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct SearchLineItem {
    id: String,
    product_id: String,
    sequence: u32,
    status: String,
    note: Option<String>,
    is_return: bool,
    return_reason: Option<String>,
    salesperson_id: Option<String>,
    gift_card_number: Option<String>,
    price_set: bool,

    #[serde(deserialize_with = "deserialize_decimal")]
    quantity: Decimal,

    // per unit
    #[serde(deserialize_with = "deserialize_decimal")]
    price: Decimal,
    #[serde(deserialize_with = "deserialize_decimal")]
    cost: Decimal,
    #[serde(deserialize_with = "deserialize_decimal")]
    discount: Decimal,
    #[serde(deserialize_with = "deserialize_decimal")]
    tax: Decimal,

    // line totals
    #[serde(deserialize_with = "deserialize_decimal")]
    price_total: Decimal,
    #[serde(deserialize_with = "deserialize_decimal")]
    cost_total: Decimal,
    #[serde(deserialize_with = "deserialize_decimal")]
    discount_total: Decimal,
    #[serde(deserialize_with = "deserialize_decimal")]
    tax_total: Decimal,

    tax_id: String,
    tax_components: Vec<TaxComponent>,

    // empty in sample data, check back here when it breaks
    customizations: Vec<Customization>,
    promotions: Vec<Promotion>,
    surcharges: Vec<LineItemSurcharge>,
}

#[derive(Debug, Deserialize)]
pub struct SearchPayment {
    id: String,
    #[serde(deserialize_with = "deserialize_decimal")]
    amount: Decimal,
    payment_date: DateTime<Utc>,
    deleted_at: Option<DateTime<Utc>>,
    billing_address_id: Option<String>,
    register_open_sequence_id: String,

    // source
    source_id: Option<String>,
    outlet_id: Option<String>,
    register_id: Option<String>,

    // type
    payment_type_id: String,
    name: String,
    retailer_payment_type_id: String,

    surcharge: Option<PaymentSurcharge>,
    external_applications: Vec<ExternalApplication>,
    external_attributes: Vec<ExternalAttribute>,
}

#[derive(Debug, Deserialize)]
pub struct SearchTaxSummary {
    id: String,
    #[serde(deserialize_with = "deserialize_decimal")]
    amount: Decimal,
}

impl From<SearchPayment> for Payment {
    fn from(s: SearchPayment) -> Self {
        Payment {
            id: s.id,
            amount: s.amount,
            date: s.payment_date,
            deleted_at: s.deleted_at,
            billing_address_id: s.billing_address_id,
            metadata: PaymentMetadata {
                register_open_sequence_id: s.register_open_sequence_id,
            },
            source: PaymentSource {
                id: s.source_id,
                outlet_id: s.outlet_id,
                register_id: s.register_id,
            },
            payment_type: PaymentType {
                id: s.payment_type_id,
                name: s.name,
                config_id: s.retailer_payment_type_id,
            },
            surcharge: s.surcharge,
            external_applications: s.external_applications,
            external_attributes: s.external_attributes,
        }
    }
}

impl From<SearchTaxSummary> for TaxSummary {
    fn from(s: SearchTaxSummary) -> Self {
        TaxSummary {
            id: s.id,
            tax: s.amount,
        }
    }
}

impl From<SearchLineItem> for LineItem {
    fn from(s: SearchLineItem) -> Self {
        LineItem {
            id: s.id,
            quantity: Some(s.quantity),
            status: Some(s.status),
            note: s.note,
            gift_card_number: s.gift_card_number,
            metadata: LineItemMetadata {
                is_price_override: s.price_set, // assumption: check this
                sequence: s.sequence,
                tax_components: s.tax_components,
            },
            pricing: Some(Pricing {
                cost: s.cost,
                cost_total: s.cost_total,
                discount: s.discount,
                discount_total: s.discount_total,
                loyalty_amount: Decimal::ZERO, // not in search response
                loyalty_amount_total: Decimal::ZERO, // not in search response
                price: s.price,
                total: s.price_total, // assumption: tax-exclusive line total
            }),
            product: Some(ProductReference { id: s.product_id }),
            customizations: s.customizations,
            promotions: s.promotions,
            surcharges: s.surcharges,
            return_info: Some(LineItemReturn {
                is_return: s.is_return,
                reason: s.return_reason,
            }),
            tax: Some(super::Tax {
                id: s.tax_id,
                amount: s.tax,      // per unit
                total: s.tax_total, // whole line
            }),
            salesperson_id: s.salesperson_id,
            source: None, // nothing matching on the search line item
        }
    }
}

impl From<SearchSale> for Sale {
    fn from(s: SearchSale) -> Self {
        let source = s.source.map(|source_type| SaleSource {
            id: s.source_id,
            outlet_id: s.outlet_id,
            register_id: s.register_id,
            source_type,
            author: s.user_id.map(|id| IdReference { id }), // assumes IdReference only has `id`
        });

        Sale {
            id: s.id,
            metadata: SaleMetadata {
                complete_open_sequence_id: s.complete_open_sequence_id,
                has_unsynced_on_account_payments: s.has_unsynced_on_account_payments,
                version: s.version,
                xero_reference: None, // not in the search response
            },
            created_at: s.created_at,
            updated_at: s.updated_at,
            deleted_at: s.deleted_at,
            date: s.sale_date,
            state: s.state,
            customer_id: s.customer_id,
            invoice_number: s.invoice_number,
            receipt_number: s.receipt_number,
            short_code: s.short_code,
            note: s.note,
            attributes: s.attributes,
            adjustments: s.adjustments,
            line_items: s.line_items.into_iter().map(LineItem::from).collect(),
            payments: s.payments.into_iter().map(Payment::from).collect(),
            taxes: s.taxes.into_iter().map(TaxSummary::from).collect(),
            totals: Some(SaleTotals {
                loyalty: Decimal::ZERO, // not in the search response
                price: s.total_price,
                price_incl_tax: s.total_price_incl,
                surcharge: s.total_surcharge,
                tax: s.total_tax,
            }),
            source,
            return_info: Some(SaleReturn {
                is_return: s.return_for.is_some(), // inferred
                original_sale_id: s.return_for,
                return_sale_ids: s.return_ids,
            }),
            external_applications: s.external_applications,
        }
    }
}
