//! The result of `TransactWriteItems`.
//!
//! Upstream: async-aws/dynamo-db src/Result/TransactWriteItemsOutput.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::json;
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::result_type;

use super::read;
use crate::value_object::{ConsumedCapacity, ItemCollectionMetrics};

/// The fields of `TransactWriteItemsOutput`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TransactWriteItemsData {
    /// `ConsumedCapacity`.
    pub consumed_capacity: Vec<ConsumedCapacity>,
    /// `ItemCollectionMetrics`.
    pub item_collection_metrics: Vec<(String, Vec<ItemCollectionMetrics>)>,
}

/// `TransactWriteItemsOutput`.
#[derive(Debug)]
pub struct TransactWriteItemsOutput(LazyResult<TransactWriteItemsData>);

result_type!(
    TransactWriteItemsOutput,
    TransactWriteItemsData,
    "AsyncAws\\DynamoDb\\Result\\TransactWriteItemsOutput"
);

impl TransactWriteItemsOutput {
    fn data(&self) -> Result<&TransactWriteItemsData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(TransactWriteItemsData {
                consumed_capacity: json::filled(&data, "ConsumedCapacity")
                    .map_or_default(|list| json::items(list, read::consumed_capacity)),
                item_collection_metrics: json::filled(&data, "ItemCollectionMetrics")
                    .map_or_default(|map| {
                        json::entries(map, |list| json::items(list, read::item_collection_metrics))
                    }),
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
}
