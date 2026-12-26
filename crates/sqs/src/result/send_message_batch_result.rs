//! The result of `SendMessageBatch`.
//!
//! Upstream: async-aws/sqs src/Result/SendMessageBatchResult.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::json;
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::result_type;

use super::read;
use crate::value_object::{BatchResultErrorEntry, SendMessageBatchResultEntry};

/// The fields of `SendMessageBatchResult`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SendMessageBatchData {
    /// `Successful`.
    pub successful: Vec<SendMessageBatchResultEntry>,
    /// `Failed`.
    pub failed: Vec<BatchResultErrorEntry>,
}

/// `SendMessageBatchResult`.
#[derive(Debug)]
pub struct SendMessageBatchResult(LazyResult<SendMessageBatchData>);

result_type!(
    SendMessageBatchResult,
    SendMessageBatchData,
    "AsyncAws\\Sqs\\Result\\SendMessageBatchResult"
);

impl SendMessageBatchResult {
    fn data(&self) -> Result<&SendMessageBatchData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(SendMessageBatchData {
                successful: json::array(&data, "Successful").map_or_default(|list| {
                    json::items(list, read::send_message_batch_result_entry)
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
    pub fn get_successful(&self) -> Result<Vec<SendMessageBatchResultEntry>> {
        Ok(self.data()?.successful.clone())
    }
}
