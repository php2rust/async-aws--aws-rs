//! The result of `PublishBatch`.
//!
//! Upstream: async-aws/sns src/Result/PublishBatchResponse.php

use php2rs_async_aws_core::exception::{Error, Result};
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::result_type;
use php2rs_async_aws_core::xml;

use super::read;
use crate::value_object::{BatchResultErrorEntry, PublishBatchResultEntry};

/// The fields of `PublishBatchResponse`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PublishBatchData {
    /// `Successful`.
    pub successful: Vec<PublishBatchResultEntry>,
    /// `Failed`.
    pub failed: Vec<BatchResultErrorEntry>,
}

/// `PublishBatchResponse`.
#[derive(Debug)]
pub struct PublishBatchResponse(LazyResult<PublishBatchData>);

result_type!(
    PublishBatchResponse,
    PublishBatchData,
    "AsyncAws\\Sns\\Result\\PublishBatchResponse"
);

impl PublishBatchResponse {
    fn data(&self) -> Result<&PublishBatchData> {
        self.0.data(|response| {
            let content = response.get_content()?;
            let document = xml::parse(content.as_bytes()).map_err(Error::runtime)?;
            let data = xml::Element::root(&document).child("PublishBatchResult");
            Ok(PublishBatchData {
                successful: data
                    .child("Successful")
                    .child("member")
                    .all()
                    .iter()
                    .map(read::publish_batch_result_entry)
                    .collect(),
                failed: data
                    .child("Failed")
                    .child("member")
                    .all()
                    .iter()
                    .map(read::batch_result_error_entry)
                    .collect(),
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
    pub fn get_successful(&self) -> Result<Vec<PublishBatchResultEntry>> {
        Ok(self.data()?.successful.clone())
    }
}
