//! The result of `ChangeMessageVisibilityBatch`.
//!
//! Upstream: async-aws/sqs src/Result/ChangeMessageVisibilityBatchResult.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::json;
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::result_type;

use super::read;
use crate::value_object::{BatchResultErrorEntry, ChangeMessageVisibilityBatchResultEntry};

/// The fields of `ChangeMessageVisibilityBatchResult`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChangeMessageVisibilityBatchData {
    /// `Successful`.
    pub successful: Vec<ChangeMessageVisibilityBatchResultEntry>,
    /// `Failed`.
    pub failed: Vec<BatchResultErrorEntry>,
}

/// `ChangeMessageVisibilityBatchResult`.
#[derive(Debug)]
pub struct ChangeMessageVisibilityBatchResult(LazyResult<ChangeMessageVisibilityBatchData>);

result_type!(
    ChangeMessageVisibilityBatchResult,
    ChangeMessageVisibilityBatchData,
    "AsyncAws\\Sqs\\Result\\ChangeMessageVisibilityBatchResult"
);

impl ChangeMessageVisibilityBatchResult {
    fn data(&self) -> Result<&ChangeMessageVisibilityBatchData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(ChangeMessageVisibilityBatchData {
                successful: json::array(&data, "Successful").map_or_default(|list| {
                    json::items(list, read::change_message_visibility_batch_result_entry)
                }),
                failed: json::array(&data, "Failed")
                    .map_or_default(|list| json::items(list, read::batch_result_error_entry)),
            })
        })
    }

    /// `getFailed()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_failed(&self) -> Result<Vec<BatchResultErrorEntry>> {
        Ok(self.data()?.failed.clone())
    }

    /// `getSuccessful()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_successful(&self) -> Result<Vec<ChangeMessageVisibilityBatchResultEntry>> {
        Ok(self.data()?.successful.clone())
    }
}
