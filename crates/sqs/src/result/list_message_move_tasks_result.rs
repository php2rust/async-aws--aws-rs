//! The result of `ListMessageMoveTasks`.
//!
//! Upstream: async-aws/sqs src/Result/ListMessageMoveTasksResult.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::json;
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::result_type;

use super::read;
use crate::value_object::ListMessageMoveTasksResultEntry;

/// The fields of `ListMessageMoveTasksResult`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListMessageMoveTasksData {
    /// `Results`.
    pub results: Vec<ListMessageMoveTasksResultEntry>,
}

/// `ListMessageMoveTasksResult`.
#[derive(Debug)]
pub struct ListMessageMoveTasksResult(LazyResult<ListMessageMoveTasksData>);

result_type!(
    ListMessageMoveTasksResult,
    ListMessageMoveTasksData,
    "AsyncAws\\Sqs\\Result\\ListMessageMoveTasksResult"
);

impl ListMessageMoveTasksResult {
    fn data(&self) -> Result<&ListMessageMoveTasksData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(ListMessageMoveTasksData {
                results: json::filled(&data, "Results").map_or_default(|list| {
                    json::items(list, read::list_message_move_tasks_result_entry)
                }),
            })
        })
    }

    /// `getResults()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_results(&self) -> Result<Vec<ListMessageMoveTasksResultEntry>> {
        Ok(self.data()?.results.clone())
    }
}
