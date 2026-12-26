//! The result of `CreateTopic`.
//!
//! Upstream: async-aws/sns src/Result/CreateTopicResponse.php

use php2rs_async_aws_core::exception::{Error, Result};
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::result_type;
use php2rs_async_aws_core::xml;

/// The fields of `CreateTopicResponse`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CreateTopicData {
    /// `TopicArn`.
    pub topic_arn: Option<String>,
}

/// `CreateTopicResponse`.
#[derive(Debug)]
pub struct CreateTopicResponse(LazyResult<CreateTopicData>);

result_type!(
    CreateTopicResponse,
    CreateTopicData,
    "AsyncAws\\Sns\\Result\\CreateTopicResponse"
);

impl CreateTopicResponse {
    fn data(&self) -> Result<&CreateTopicData> {
        self.0.data(|response| {
            let content = response.get_content()?;
            let document = xml::parse(content.as_bytes()).map_err(Error::runtime)?;
            let data = xml::Element::root(&document).child("CreateTopicResult");
            Ok(CreateTopicData {
                topic_arn: xml::text(&data, "TopicArn"),
            })
        })
    }

    /// `getTopicArn()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_topic_arn(&self) -> Result<Option<String>> {
        Ok(self.data()?.topic_arn.clone())
    }
}
