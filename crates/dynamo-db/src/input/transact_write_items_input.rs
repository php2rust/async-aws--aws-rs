//! The input of `TransactWriteItems`.
//!
//! Upstream: async-aws/dynamo-db src/Input/TransactWriteItemsInput.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload::{self, Enum};
use php2rs_async_aws_core::request::{Request, json_rpc_request};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};
use uuid::Uuid;

use crate::enums::{return_consumed_capacity, return_item_collection_metrics};
use crate::value_object::TransactWriteItem;

/// `TransactWriteItemsInput`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TransactWriteItemsInput {
    /// `@region`.
    pub region: Option<String>,
    /// `TransactItems`.
    pub transact_items: Option<Vec<TransactWriteItem>>,
    /// `ReturnConsumedCapacity`.
    pub return_consumed_capacity: Option<String>,
    /// `ReturnItemCollectionMetrics`.
    pub return_item_collection_metrics: Option<String>,
    /// `ClientRequestToken`.
    pub client_request_token: Option<String>,
}

impl TransactWriteItemsInput {
    const CLASS: &'static str = "AsyncAws\\DynamoDb\\Input\\TransactWriteItemsInput";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value =
            payload::required(self.transact_items.as_deref(), "TransactItems", Self::CLASS)?;
        body.insert(
            Key::from("TransactItems"),
            payload::list(value, |value| value.request_body().map(Value::Array))?,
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
        let token = self
            .client_request_token
            .clone()
            .unwrap_or_else(|| Uuid::new_v4().to_string());
        body.insert(Key::from("ClientRequestToken"), Value::from(token));
        Ok(body)
    }
}

impl Input for TransactWriteItemsInput {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_request(
            "DynamoDB_20120810.TransactWriteItems",
            &self.request_body()?,
        )
    }
}
