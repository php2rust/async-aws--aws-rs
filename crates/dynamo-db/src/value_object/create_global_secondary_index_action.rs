//! `CreateGlobalSecondaryIndexAction`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/CreateGlobalSecondaryIndexAction.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::payload;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use super::{
    KeySchemaElement, OnDemandThroughput, Projection, ProvisionedThroughput, WarmThroughput,
};

/// `CreateGlobalSecondaryIndexAction`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CreateGlobalSecondaryIndexAction {
    /// `IndexName`.
    pub index_name: String,
    /// `KeySchema`.
    pub key_schema: Vec<KeySchemaElement>,
    /// `Projection`.
    pub projection: Projection,
    /// `ProvisionedThroughput`.
    pub provisioned_throughput: Option<ProvisionedThroughput>,
    /// `OnDemandThroughput`.
    pub on_demand_throughput: Option<OnDemandThroughput>,
    /// `WarmThroughput`.
    pub warm_throughput: Option<WarmThroughput>,
}

impl CreateGlobalSecondaryIndexAction {
    /// `getIndexName()`.
    #[must_use]
    pub fn get_index_name(&self) -> &str {
        &self.index_name
    }

    /// `getKeySchema()`.
    #[must_use]
    pub fn get_key_schema(&self) -> &[KeySchemaElement] {
        &self.key_schema
    }

    /// `getOnDemandThroughput()`.
    #[must_use]
    pub const fn get_on_demand_throughput(&self) -> Option<&OnDemandThroughput> {
        self.on_demand_throughput.as_ref()
    }

    /// `getProjection()`.
    #[must_use]
    pub const fn get_projection(&self) -> &Projection {
        &self.projection
    }

    /// `getProvisionedThroughput()`.
    #[must_use]
    pub const fn get_provisioned_throughput(&self) -> Option<&ProvisionedThroughput> {
        self.provisioned_throughput.as_ref()
    }

    /// `getWarmThroughput()`.
    #[must_use]
    pub const fn get_warm_throughput(&self) -> Option<&WarmThroughput> {
        self.warm_throughput.as_ref()
    }

    /// `requestBody()`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for a name that an enum does not know.
    pub fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        body.insert(
            Key::from("IndexName"),
            Value::from(self.index_name.as_str()),
        );
        body.insert(
            Key::from("KeySchema"),
            payload::list(&self.key_schema, |value| {
                value.request_body().map(Value::Array)
            })?,
        );
        body.insert(
            Key::from("Projection"),
            self.projection.request_body().map(Value::Array)?,
        );
        if let Some(value) = &self.provisioned_throughput {
            body.insert(
                Key::from("ProvisionedThroughput"),
                Value::Array(value.request_body()),
            );
        }
        if let Some(value) = &self.on_demand_throughput {
            body.insert(
                Key::from("OnDemandThroughput"),
                Value::Array(value.request_body()),
            );
        }
        if let Some(value) = &self.warm_throughput {
            body.insert(
                Key::from("WarmThroughput"),
                Value::Array(value.request_body()),
            );
        }
        Ok(body)
    }
}
