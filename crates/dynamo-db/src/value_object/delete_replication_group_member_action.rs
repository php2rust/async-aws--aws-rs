//! `DeleteReplicationGroupMemberAction`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/DeleteReplicationGroupMemberAction.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `DeleteReplicationGroupMemberAction`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeleteReplicationGroupMemberAction {
    /// `RegionName`.
    pub region_name: String,
}

impl DeleteReplicationGroupMemberAction {
    /// `getRegionName()`.
    #[must_use]
    pub fn get_region_name(&self) -> &str {
        &self.region_name
    }

    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut body = PhpArray::new();
        body.insert(
            Key::from("RegionName"),
            Value::from(self.region_name.as_str()),
        );
        body
    }
}
