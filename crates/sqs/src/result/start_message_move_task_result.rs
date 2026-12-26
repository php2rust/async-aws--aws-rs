//! The result of `StartMessageMoveTask`.
//!
//! Upstream: async-aws/sqs src/Result/StartMessageMoveTaskResult.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::json;
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::result_type;

/// The fields of `StartMessageMoveTaskResult`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StartMessageMoveTaskData {
    /// `TaskHandle`.
    pub task_handle: Option<String>,
}

/// `StartMessageMoveTaskResult`.
#[derive(Debug)]
pub struct StartMessageMoveTaskResult(LazyResult<StartMessageMoveTaskData>);

result_type!(
    StartMessageMoveTaskResult,
    StartMessageMoveTaskData,
    "AsyncAws\\Sqs\\Result\\StartMessageMoveTaskResult"
);

impl StartMessageMoveTaskResult {
    fn data(&self) -> Result<&StartMessageMoveTaskData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(StartMessageMoveTaskData {
                task_handle: json::string(&data, "TaskHandle"),
            })
        })
    }

    /// `getTaskHandle()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_task_handle(&self) -> Result<Option<String>> {
        Ok(self.data()?.task_handle.clone())
    }
}
