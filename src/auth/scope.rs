use core::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::LsError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Scope {
    AuditRead,

    ProductsRead,
    ProductsWrite,
    ProductsReadPriceBooks,
    ProductsWritePriceBooks,

    CustomersRead,
    CustomersWrite,

    SalesRead,
    SalesWrite,

    FulfillmentsRead,
    FulfillmentsWrite,

    InventoryRead,
    InventoryWrite,

    PaymentsRead,
    PaymentsWrite,

    // ...
    Webhooks,
}

impl fmt::Display for Scope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let scope = match self {
            Scope::AuditRead => "audit:read",

            Scope::ProductsRead => "products:read",
            Scope::ProductsWrite => "products:write",
            Scope::ProductsReadPriceBooks => "products:read:price_books",
            Scope::ProductsWritePriceBooks => "products:write:price_books",

            Scope::CustomersRead => "customers:read",
            Scope::CustomersWrite => "customers:write",

            Scope::SalesRead => "sales:read",
            Scope::SalesWrite => "sales:write",

            Scope::FulfillmentsRead => "fulfillments:read",
            Scope::FulfillmentsWrite => "fulfillments:write",

            Scope::InventoryRead => "inventory:read",
            Scope::InventoryWrite => "inventory:write",

            Scope::PaymentsRead => "payments:read",
            Scope::PaymentsWrite => "payments:write",

            Scope::Webhooks => "webhooks",
        };

        write!(f, "{scope}")
    }
}

impl Scope {
    pub fn join(scopes: &[Scope]) -> String {
        scopes
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn parse(scopes: &str) -> Vec<Self> {
        scopes
            .split_whitespace()
            .filter_map(|scope| scope.parse().ok())
            .collect()
    }

    pub fn all() -> Vec<Self> {
        vec![
            Self::AuditRead,
            Self::ProductsRead,
            Self::ProductsWrite,
            Self::ProductsReadPriceBooks,
            Self::ProductsWritePriceBooks,
            Self::CustomersRead,
            Self::CustomersWrite,
            Self::SalesRead,
            Self::SalesWrite,
            Self::FulfillmentsRead,
            Self::FulfillmentsWrite,
            Self::InventoryRead,
            Self::InventoryWrite,
            Self::PaymentsRead,
            Self::PaymentsWrite,
            Self::Webhooks,
        ]
    }
}

impl FromStr for Scope {
    type Err = LsError;

    fn from_str(scope: &str) -> Result<Self, Self::Err> {
        match scope {
            "audit:read" => Ok(Self::AuditRead),

            "products:read" => Ok(Self::ProductsRead),
            "products:write" => Ok(Self::ProductsWrite),
            "products:read:price_books" => Ok(Self::ProductsReadPriceBooks),
            "products:write:price_books" => Ok(Self::ProductsWritePriceBooks),

            "customers:read" => Ok(Self::CustomersRead),
            "customers:write" => Ok(Self::CustomersWrite),

            "sales:read" => Ok(Self::SalesRead),
            "sales:write" => Ok(Self::SalesWrite),

            "payments:read" => Ok(Self::PaymentsRead),
            "payments:write" => Ok(Self::PaymentsWrite),

            "fulfillments:read" => Ok(Self::FulfillmentsRead),
            "fulfillments:write" => Ok(Self::FulfillmentsWrite),

            "webhooks" => Ok(Self::Webhooks),

            _ => Err(LsError::OAuth(format!("Unknown scope '{scope}'"))),
        }
    }
}
