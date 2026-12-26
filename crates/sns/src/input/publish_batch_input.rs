//! The input of `PublishBatch`.
//!
//! Upstream: async-aws/sns src/Input/PublishBatchInput.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload;
use php2rs_async_aws_core::request::Request;
use php2rs_compatibility_tools::value::{PhpArray, Value};

use crate::value_object::PublishBatchRequestEntry;

/// `PublishBatchInput`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PublishBatchInput {
    /// `@region`.
    pub region: Option<String>,
    /// `TopicArn`.
    pub topic_arn: Option<String>,
    /// `PublishBatchRequestEntries`.
    pub publish_batch_request_entries: Option<Vec<PublishBatchRequestEntry>>,
}

impl PublishBatchInput {
    const CLASS: &'static str = "AsyncAws\\Sns\\Input\\PublishBatchInput";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value = payload::required(self.topic_arn.as_deref(), "TopicArn", Self::CLASS)?;
        body.insert("TopicArn", Value::from(value));
        let value = payload::required(
            self.publish_batch_request_entries.as_deref(),
            "PublishBatchRequestEntries",
            Self::CLASS,
        )?;
        for (index, item) in value.iter().enumerate() {
            payload::nest(
                &mut body,
                &format!("PublishBatchRequestEntries.member.{}", index + 1),
                &item.request_body(),
            );
        }
        Ok(body)
    }
}

impl Input for PublishBatchInput {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        Ok(payload::query_request(
            "PublishBatch",
            "2010-03-31",
            &self.request_body()?,
        ))
    }
}
