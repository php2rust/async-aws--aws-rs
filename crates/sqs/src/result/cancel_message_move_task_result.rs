//! The result of `CancelMessageMoveTask`.
//!
//! Upstream: async-aws/sqs src/Result/CancelMessageMoveTaskResult.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::json;
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::result_type;

/// The fields of `CancelMessageMoveTaskResult`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CancelMessageMoveTaskData {
    /// `ApproximateNumberOfMessagesMoved`.
    pub approximate_number_of_messages_moved: Option<i64>,
}

/// `CancelMessageMoveTaskResult`.
#[derive(Debug)]
pub struct CancelMessageMoveTaskResult(LazyResult<CancelMessageMoveTaskData>);

result_type!(
    CancelMessageMoveTaskResult,
    CancelMessageMoveTaskData,
    "AsyncAws\\Sqs\\Result\\CancelMessageMoveTaskResult"
);

impl CancelMessageMoveTaskResult {
    fn data(&self) -> Result<&CancelMessageMoveTaskData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(CancelMessageMoveTaskData {
                approximate_number_of_messages_moved: json::int(
                    &data,
                    "ApproximateNumberOfMessagesMoved",
                ),
            })
        })
    }

    /// `getApproximateNumberOfMessagesMoved()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_approximate_number_of_messages_moved(&self) -> Result<Option<i64>> {
        Ok(self.data()?.approximate_number_of_messages_moved)
    }
}
