//! The result of `UpdateTimeToLive`.
//!
//! Upstream: async-aws/dynamo-db src/Result/UpdateTimeToLiveOutput.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::json;
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::result_type;

use super::read;
use crate::value_object::TimeToLiveSpecification;

/// The fields of `UpdateTimeToLiveOutput`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UpdateTimeToLiveData {
    /// `TimeToLiveSpecification`.
    pub time_to_live_specification: Option<TimeToLiveSpecification>,
}

/// `UpdateTimeToLiveOutput`.
#[derive(Debug)]
pub struct UpdateTimeToLiveOutput(LazyResult<UpdateTimeToLiveData>);

result_type!(
    UpdateTimeToLiveOutput,
    UpdateTimeToLiveData,
    "AsyncAws\\DynamoDb\\Result\\UpdateTimeToLiveOutput"
);

impl UpdateTimeToLiveOutput {
    fn data(&self) -> Result<&UpdateTimeToLiveData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(UpdateTimeToLiveData {
                time_to_live_specification: json::filled(&data, "TimeToLiveSpecification")
                    .map(read::time_to_live_specification),
            })
        })
    }

    /// `getTimeToLiveSpecification()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_time_to_live_specification(&self) -> Result<Option<TimeToLiveSpecification>> {
        Ok(self.data()?.time_to_live_specification.clone())
    }
}
