//! The result of `UpdateItem`.
//!
//! Upstream: async-aws/dynamo-db src/Result/UpdateItemOutput.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::json;
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::result_type;

use super::read;
use crate::value_object::{AttributeMap, ConsumedCapacity, ItemCollectionMetrics};

/// The fields of `UpdateItemOutput`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UpdateItemData {
    /// `Attributes`.
    pub attributes: AttributeMap,
    /// `ConsumedCapacity`.
    pub consumed_capacity: Option<ConsumedCapacity>,
    /// `ItemCollectionMetrics`.
    pub item_collection_metrics: Option<ItemCollectionMetrics>,
}

/// `UpdateItemOutput`.
#[derive(Debug)]
pub struct UpdateItemOutput(LazyResult<UpdateItemData>);

result_type!(
    UpdateItemOutput,
    UpdateItemData,
    "AsyncAws\\DynamoDb\\Result\\UpdateItemOutput"
);

impl UpdateItemOutput {
    fn data(&self) -> Result<&UpdateItemData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(UpdateItemData {
                attributes: json::filled(&data, "Attributes").map_or_default(read::attribute_map),
                consumed_capacity: json::filled(&data, "ConsumedCapacity")
                    .map(read::consumed_capacity),
                item_collection_metrics: json::filled(&data, "ItemCollectionMetrics")
                    .map(read::item_collection_metrics),
            })
        })
    }

    /// `getAttributes()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_attributes(&self) -> Result<AttributeMap> {
        Ok(self.data()?.attributes.clone())
    }

    /// `getConsumedCapacity()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_consumed_capacity(&self) -> Result<Option<ConsumedCapacity>> {
        Ok(self.data()?.consumed_capacity.clone())
    }

    /// `getItemCollectionMetrics()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_item_collection_metrics(&self) -> Result<Option<ItemCollectionMetrics>> {
        Ok(self.data()?.item_collection_metrics.clone())
    }
}
