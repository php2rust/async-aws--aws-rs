//! The result of `BatchWriteItem`.
//!
//! Upstream: async-aws/dynamo-db src/Result/BatchWriteItemOutput.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::json;
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::result_type;

use super::read;
use crate::value_object::{ConsumedCapacity, ItemCollectionMetrics, WriteRequest};

/// The fields of `BatchWriteItemOutput`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BatchWriteItemData {
    /// `UnprocessedItems`.
    pub unprocessed_items: Vec<(String, Vec<WriteRequest>)>,
    /// `ItemCollectionMetrics`.
    pub item_collection_metrics: Vec<(String, Vec<ItemCollectionMetrics>)>,
    /// `ConsumedCapacity`.
    pub consumed_capacity: Vec<ConsumedCapacity>,
}

/// `BatchWriteItemOutput`.
#[derive(Debug)]
pub struct BatchWriteItemOutput(LazyResult<BatchWriteItemData>);

result_type!(
    BatchWriteItemOutput,
    BatchWriteItemData,
    "AsyncAws\\DynamoDb\\Result\\BatchWriteItemOutput"
);

impl BatchWriteItemOutput {
    fn data(&self) -> Result<&BatchWriteItemData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(BatchWriteItemData {
                unprocessed_items: json::filled(&data, "UnprocessedItems").map_or_default(|map| {
                    json::entries(map, |list| json::items(list, read::write_request))
                }),
                item_collection_metrics: json::filled(&data, "ItemCollectionMetrics")
                    .map_or_default(|map| {
                        json::entries(map, |list| json::items(list, read::item_collection_metrics))
                    }),
                consumed_capacity: json::filled(&data, "ConsumedCapacity")
                    .map_or_default(|list| json::items(list, read::consumed_capacity)),
            })
        })
    }

    /// `getConsumedCapacity()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_consumed_capacity(&self) -> Result<Vec<ConsumedCapacity>> {
        Ok(self.data()?.consumed_capacity.clone())
    }

    /// `getItemCollectionMetrics()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_item_collection_metrics(&self) -> Result<Vec<(String, Vec<ItemCollectionMetrics>)>> {
        Ok(self.data()?.item_collection_metrics.clone())
    }

    /// `getUnprocessedItems()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_unprocessed_items(&self) -> Result<Vec<(String, Vec<WriteRequest>)>> {
        Ok(self.data()?.unprocessed_items.clone())
    }
}
