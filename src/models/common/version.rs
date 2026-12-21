use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct VersionRange {
    pub min: Option<u64>,
    pub max: Option<u64>,
}

impl VersionRange {
    pub fn max(&self) -> u64 {
        self.max.unwrap_or(0)
    }

    pub fn min(&self) -> u64 {
        self.min.unwrap_or(0)
    }
}
