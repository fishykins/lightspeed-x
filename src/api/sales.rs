use crate::{
    LsResult,
    api::{SearchResponse, get_listed_item},
    http::{LightspeedClientInner, Request},
    models::{
        common::{ListResponse, ObjectResponse},
        sales::{Sale, SearchSale},
    },
};
use chrono::{DateTime, Datelike, SecondsFormat, TimeZone, Utc};
use rust_decimal::Decimal;
use serde::de::DeserializeOwned;
use std::sync::Arc;
use uuid::Uuid;

const MAX_CALLS: usize = 32;
const PAGE_SIZE: usize = 1000;

pub struct Sales {
    pub(crate) client: Arc<LightspeedClientInner>,
}

impl Sales {
    pub async fn get(&self, uuid: Uuid) -> LsResult<Sale> {
        let request = Request::get(format!("sales/{}", uuid));
        let result: ObjectResponse<Sale> = self.client.request(request).await?;
        Ok(result.data)
    }

    pub async fn get_all(&self) -> LsResult<Vec<Sale>> {
        let result: ListResponse<Sale> =
            get_listed_item(self.client.clone(), "sales", PAGE_SIZE, MAX_CALLS).await?;
        Ok(result.data)
    }

    /// Depending on get_data, this will either return a Uuid or a Sale.
    async fn search_agnostic<T>(
        &self,
        query: &SalesQuery,
        get_data: bool,
    ) -> LsResult<SearchResponse<T>>
    where
        T: DeserializeOwned,
    {
        let mut request = Request::get("search").with_query("type", "sales");
        macro_rules! add_query {
            ($key:literal, $value:expr) => {
                if let Some(value) = &$value {
                    request = request.with_query($key, value.to_string());
                }
            };
        }

        add_query!("time_from", query.time_from);
        add_query!("time_to", query.time_to);
        add_query!("timezone", query.timezone);
        add_query!("invoice_number", query.invoice_number);
        add_query!("customer_id", query.customer_id);
        add_query!("user_id", query.user_id);
        add_query!("outlet_id", query.outlet_id);
        add_query!("sale_total", query.sale_total);
        add_query!("customer_name", query.customer_name);
        add_query!("order_by", query.order_by);
        add_query!("order_direction", query.order_direction);
        add_query!("offset", query.offset);
        add_query!("page_size", query.page_size);

        // Return only the Uuid.
        add_query!("include_related", Some(get_data));

        if let Some(value) = &query.date_from {
            request = request.with_query(
                "date_from",
                value.to_rfc3339_opts(SecondsFormat::AutoSi, true),
            );
        }
        if let Some(value) = &query.date_to {
            request = request.with_query(
                "date_to",
                value.to_rfc3339_opts(SecondsFormat::AutoSi, true),
            );
        }
        if let Some(value) = &query.sale_total {
            request = request.with_query("sale_total", value.to_string());
        }

        for value in &query.state {
            let value = serde_json::to_value(value).expect("sale state serializes to a string");
            request = request.with_query("state", value.as_str().expect("sale state is a string"));
        }
        for value in &query.attributes {
            request = request.with_query("attributes", value);
        }
        for value in &query.register_id {
            request = request.with_query("register_id", value.to_string());
        }
        for value in &query.payment_type_id {
            request = request.with_query("payment_type_id", value.to_string());
        }
        for value in &query.product_id {
            request = request.with_query("product_id", value.to_string());
        }

        self.client.request(request).await
    }

    /// Calls the api once and returns the raw search data.
    pub async fn search(&self, query: &SalesQuery) -> LsResult<SearchResponse<SearchSale>> {
        self.search_agnostic(query, true).await
    }

    /// Calls the api once and returns the raw search data.
    pub async fn search_ids(&self, query: &SalesQuery) -> LsResult<SearchResponse<Uuid>> {
        self.search_agnostic(query, false).await
    }

    /// Multi-page search function that absorbs the search data and returns a clean vec.
    pub async fn search_all(&self, mut query: SalesQuery) -> LsResult<Vec<Sale>> {
        let mut sales = Vec::new();
        let mut offset = 0;
        loop {
            query.offset = Some(offset);
            query.page_size = Some(PAGE_SIZE);
            let page: SearchResponse<SearchSale> = self.search(&query).await?;
            let received = page.data.len();
            sales.extend(page.data);
            if received < PAGE_SIZE || offset > 10000 {
                return Ok(sales.into_iter().map(|s| s.into()).collect());
            }
            offset += received;
        }
    }

    /// Multi-page search function that absorbs the search data and returns a clean vec.
    pub async fn search_all_ids(&self, mut query: SalesQuery) -> LsResult<Vec<Uuid>> {
        let mut sales = Vec::new();
        let mut offset = 0;
        loop {
            query.offset = Some(offset);
            query.page_size = Some(PAGE_SIZE);
            let page: SearchResponse<Uuid> = self.search_ids(&query).await?;
            let received = page.data.len();
            sales.extend(page.data);
            if received < PAGE_SIZE || offset > 10000 {
                return Ok(sales);
            }
            offset += received;
        }
    }

    /// Gets all sales in an open workflow state.
    pub async fn get_open_sale_ids(&self) -> LsResult<Vec<Uuid>> {
        self.search_all_ids(SalesQuery {
            state: vec![
                crate::models::sales::SaleState::Pending,
                crate::models::sales::SaleState::OnAccount,
                crate::models::sales::SaleState::AwaitingDispatch,
                crate::models::sales::SaleState::AwaitingPickup,
            ],
            ..SalesQuery::default()
        })
        .await
    }

    /// Gets all sales whose sale date falls in the most recent occurrence of the month.
    /// `month` must be in the range 1 through 12. Pass `year` to select a specific year.
    pub async fn get_sale_ids_for_month(
        &self,
        month: u32,
        year: Option<i32>,
    ) -> LsResult<Vec<Uuid>> {
        if !(1..=12).contains(&month) {
            return Err(crate::LsError::Other(format!(
                "month must be between 1 and 12, got {month}"
            )));
        }

        let now = Utc::now();
        let year = year.unwrap_or_else(|| {
            if month <= now.month() {
                now.year()
            } else {
                now.year() - 1
            }
        });
        let from = Utc
            .with_ymd_and_hms(year, month, 1, 0, 0, 0)
            .single()
            .expect("valid first day of month");
        let (next_year, next_month) = if month == 12 {
            (year + 1, 1)
        } else {
            (year, month + 1)
        };
        let to = Utc
            .with_ymd_and_hms(next_year, next_month, 1, 0, 0, 0)
            .single()
            .expect("valid first day of next month");

        self.search_all_ids(SalesQuery {
            date_from: Some(from),
            date_to: Some(to),
            ..SalesQuery::default()
        })
        .await
    }

    /// Gets all sales currently awaiting dispatch.
    pub async fn get_sale_ids_awaiting_dispatch(&self) -> LsResult<Vec<Uuid>> {
        self.search_all_ids(SalesQuery {
            state: vec![crate::models::sales::SaleState::AwaitingDispatch],
            ..SalesQuery::default()
        })
        .await
    }

    /// Gets the most recent `count` sales, ordered by sale date descending.
    pub async fn get_last_sale_ids(&self, count: usize) -> LsResult<Vec<Uuid>> {
        if count == 0 {
            return Ok(Vec::new());
        }
        let mut query = SalesQuery {
            order_by: Some("date".to_owned()),
            order_direction: Some("desc".to_owned()),
            ..SalesQuery::default()
        };
        let mut sales = Vec::with_capacity(count.min(PAGE_SIZE));
        while sales.len() < count {
            let page_size = (count - sales.len()).min(PAGE_SIZE);
            query.offset = Some(sales.len());
            query.page_size = Some(page_size);
            let page = self.search_ids(&query).await?;
            let received = page.data.len();
            sales.extend(page.data);
            if received < page_size {
                break;
            }
        }
        Ok(sales)
    }
}

/// Filters and pagination options accepted by the sales search endpoint.
/// The raw field include_related is not exposed as it changes the payload.
#[derive(Debug, Clone, Default)]
pub struct SalesQuery {
    pub date_from: Option<DateTime<Utc>>,
    pub date_to: Option<DateTime<Utc>>,
    pub time_from: Option<String>,
    pub time_to: Option<String>,
    pub timezone: Option<String>,
    pub state: Vec<crate::models::sales::SaleState>,
    pub attributes: Vec<String>,
    pub invoice_number: Option<String>,
    pub customer_id: Option<String>,
    pub user_id: Option<String>,
    pub outlet_id: Option<String>,
    pub register_id: Vec<Uuid>,
    pub payment_type_id: Vec<Uuid>,
    pub product_id: Vec<Uuid>,
    pub sale_total: Option<Decimal>,
    pub customer_name: Option<String>,
    pub order_by: Option<String>,
    pub order_direction: Option<String>,
    pub offset: Option<usize>,
    pub page_size: Option<usize>,
}
