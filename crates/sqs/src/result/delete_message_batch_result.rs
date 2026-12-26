//! The result of `DeleteMessageBatch`.
//!
//! Upstream: async-aws/sqs src/Result/DeleteMessageBatchResult.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::json;
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::result_type;

use super::read;
use crate::value_object::{BatchResultErrorEntry, DeleteMessageBatchResultEntry};

/// The fields of `DeleteMessageBatchResult`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeleteMessageBatchData {
    /// `Successful`.
    pub successful: Vec<DeleteMessageBatchResultEntry>,
    /// `Failed`.
    pub failed: Vec<BatchResultErrorEntry>,
}

/// `DeleteMessageBatchResult`.
#[derive(Debug)]
pub struct DeleteMessageBatchResult(LazyResult<DeleteMessageBatchData>);

result_type!(
    DeleteMessageBatchResult,
    DeleteMessageBatchData,
    "AsyncAws\\Sqs\\Result\\DeleteMessageBatchResult"
);

impl DeleteMessageBatchResult {
    fn data(&self) -> Result<&DeleteMessageBatchData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(DeleteMessageBatchData {
                successful: json::array(&data, "Successful").map_or_default(|list| {
                    json::items(list, read::delete_message_batch_result_entry)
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
    pub fn get_successful(&self) -> Result<Vec<DeleteMessageBatchResultEntry>> {
        Ok(self.data()?.successful.clone())
    }
}
