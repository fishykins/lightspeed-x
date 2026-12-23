use std::sync::Arc;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    LsResult,
    api::{Payload, get_listed_item},
    http::{LightspeedClientInner, Request},
    models::{
        common::{ListResponse, ObjectResponse},
        fulfillments::{Fulfillment, FulfillmentState},
    },
};

const MAX_CALLS: usize = 32;
const PAGE_SIZE: usize = 100;

#[derive(Deserialize)]
struct FulfillmentsResponse {
    data: Vec<Fulfillment>,
    #[serde(default)]
    version: Option<crate::models::common::VersionRange>,
}

/// Access to the Lightspeed X fulfillments endpoint.
pub struct Fulfillments {
    pub(crate) client: Arc<LightspeedClientInner>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fulfilled {
    id: String,
    version: i32,
}

impl Fulfillments {
    /// Gets a fulfillment by its ID.
    pub async fn get(&self, id: Uuid) -> LsResult<Fulfillment> {
        let request = Request::get(format!("fulfillments/{id}"));
        let result: ObjectResponse<Fulfillment> = self.client.request(request).await?;
        Ok(result.data)
    }

    /// Mark a sale as fulfilled.
    pub async fn fulfill(&self, id: Uuid) -> LsResult<Fulfilled> {
        let payload = Payload::new().insert("sale_id", id).build();
        let request = Request::post(format!("fulfillments/fulfill")).with_payload(payload);
        let result: ObjectResponse<Fulfilled> = self.client.request(request).await?;
        Ok(result.data)
    }

    /// Gets fulfillments from the fulfillments endpoint, following available pages.
    pub async fn get_all(&self) -> LsResult<ListResponse<Fulfillment>> {
        get_listed_item(self.client.clone(), "fulfillments", PAGE_SIZE, MAX_CALLS).await
    }

    /// Gets all fulfillments that have not reached the fulfilled state.
    pub async fn get_open(&self) -> LsResult<Vec<Fulfillment>> {
        let states = [
            FulfillmentState::Open,
            FulfillmentState::Started,
            FulfillmentState::Picked,
            FulfillmentState::Packed,
        ];
        let mut request =
            Request::get("fulfillments").with_query("page_size", PAGE_SIZE.to_string());
        for state in &states {
            request = request.with_query("fulfillment_state", state.to_string());
        }

        let mut response: FulfillmentsResponse = self.client.request(request).await?;
        let mut calls = MAX_CALLS;
        while response.data.len() == PAGE_SIZE && calls > 0 {
            let Some(version) = response.version.as_ref() else {
                break;
            };
            let mut request = Request::get("fulfillments")
                .with_query("page_size", PAGE_SIZE.to_string())
                .with_query("after", version.max().to_string());
            for state in &states {
                request = request.with_query("fulfillment_state", state.to_string());
            }

            let next: FulfillmentsResponse = self.client.request(request).await?;
            if next.data.is_empty() {
                break;
            }
            let received = next.data.len();
            response.data.extend(next.data);
            response.version = next.version;
            calls -= 1;
            if received < PAGE_SIZE {
                break;
            }
        }
        Ok(response.data)
    }

    /// Gets fulfillment summaries for a sale.
    pub async fn get_for_sale(&self, sale_id: Uuid) -> LsResult<ListResponse<Fulfillment>> {
        let request = Request::get("fulfillments").with_query("sale_id", sale_id.to_string());
        self.client.request(request).await
    }
}
