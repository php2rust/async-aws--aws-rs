//! `CreateGlobalTableWitnessGroupMemberAction`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/CreateGlobalTableWitnessGroupMemberAction.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `CreateGlobalTableWitnessGroupMemberAction`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CreateGlobalTableWitnessGroupMemberAction {
    /// `RegionName`.
    pub region_name: String,
}

impl CreateGlobalTableWitnessGroupMemberAction {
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
