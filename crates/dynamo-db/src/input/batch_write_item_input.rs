//! The input of `BatchWriteItem`.
//!
//! Upstream: async-aws/dynamo-db src/Input/BatchWriteItemInput.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload::{self, Enum};
use php2rs_async_aws_core::request::{Request, json_rpc_request};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use crate::enums::{return_consumed_capacity, return_item_collection_metrics};
use crate::value_object::WriteRequest;

/// `BatchWriteItemInput`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BatchWriteItemInput {
    /// `@region`.
    pub region: Option<String>,
    /// `RequestItems`.
    pub request_items: Option<Vec<(String, Vec<WriteRequest>)>>,
    /// `ReturnConsumedCapacity`.
    pub return_consumed_capacity: Option<String>,
    /// `ReturnItemCollectionMetrics`.
    pub return_item_collection_metrics: Option<String>,
}

impl BatchWriteItemInput {
    const CLASS: &'static str = "AsyncAws\\DynamoDb\\Input\\BatchWriteItemInput";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value = payload::required(self.request_items.as_deref(), "RequestItems", Self::CLASS)?;
        body.insert(
            Key::from("RequestItems"),
            payload::map_of(value, |value| {
                payload::list_of(value, |value| Value::Array(value.request_body()))
            }),
        );
        if let Some(value) = &self.return_consumed_capacity {
            body.insert(
                Key::from("ReturnConsumedCapacity"),
                payload::enumeration(
                    value,
                    "ReturnConsumedCapacity",
                    Self::CLASS,
                    Enum {
                        name: "ReturnConsumedCapacity",
                        exists: return_consumed_capacity::exists,
                    },
                )?,
            );
        }
        if let Some(value) = &self.return_item_collection_metrics {
            body.insert(
                Key::from("ReturnItemCollectionMetrics"),
                payload::enumeration(
                    value,
                    "ReturnItemCollectionMetrics",
                    Self::CLASS,
                    Enum {
                        name: "ReturnItemCollectionMetrics",
                        exists: return_item_collection_metrics::exists,
                    },
                )?,
            );
        }
        Ok(body)
    }
}

impl Input for BatchWriteItemInput {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_request("DynamoDB_20120810.BatchWriteItem", &self.request_body()?)
    }
}
