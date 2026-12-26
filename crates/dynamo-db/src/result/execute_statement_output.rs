//! The result of `ExecuteStatement`.
//!
//! Upstream: async-aws/dynamo-db src/Result/ExecuteStatementOutput.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::json;
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::result_type;

use super::read;
use crate::value_object::{AttributeMap, ConsumedCapacity};

/// The fields of `ExecuteStatementOutput`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExecuteStatementData {
    /// `Items`.
    pub items: Vec<AttributeMap>,
    /// `NextToken`.
    pub next_token: Option<String>,
    /// `ConsumedCapacity`.
    pub consumed_capacity: Option<ConsumedCapacity>,
    /// `LastEvaluatedKey`.
    pub last_evaluated_key: AttributeMap,
}

/// `ExecuteStatementOutput`.
#[derive(Debug)]
pub struct ExecuteStatementOutput(LazyResult<ExecuteStatementData>);

result_type!(
    ExecuteStatementOutput,
    ExecuteStatementData,
    "AsyncAws\\DynamoDb\\Result\\ExecuteStatementOutput"
);

impl ExecuteStatementOutput {
    fn data(&self) -> Result<&ExecuteStatementData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(ExecuteStatementData {
                items: json::filled(&data, "Items")
                    .map_or_default(|list| json::items(list, read::attribute_map)),
                next_token: json::string(&data, "NextToken"),
                consumed_capacity: json::filled(&data, "ConsumedCapacity")
                    .map(read::consumed_capacity),
                last_evaluated_key: json::filled(&data, "LastEvaluatedKey")
                    .map_or_default(read::attribute_map),
            })
        })
    }

    /// `getConsumedCapacity()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_consumed_capacity(&self) -> Result<Option<ConsumedCapacity>> {
        Ok(self.data()?.consumed_capacity.clone())
    }

    /// `getItems()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_items(&self) -> Result<Vec<AttributeMap>> {
        Ok(self.data()?.items.clone())
    }

    /// `getLastEvaluatedKey()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_last_evaluated_key(&self) -> Result<AttributeMap> {
        Ok(self.data()?.last_evaluated_key.clone())
    }

    /// `getNextToken()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_next_token(&self) -> Result<Option<String>> {
        Ok(self.data()?.next_token.clone())
    }
}
