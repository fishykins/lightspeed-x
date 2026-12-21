use serde::Deserialize;

use crate::models::common::VersionRange;

/// Generic response returned by the Lightspeed search endpoint.
///
/// Choose the item type based on the requested resource and whether
/// `include_related` is enabled (`String` for ID-only results).
#[derive(Debug, Deserialize)]
pub struct SearchResponse<T> {
    pub data: Vec<T>,
    #[serde(default)]
    pub total_count: Option<usize>,
    #[serde(default)]
    pub version: Option<VersionRange>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}
