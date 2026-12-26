//! The result of `Publish`.
//!
//! Upstream: async-aws/sns src/Result/PublishResponse.php

mod create_endpoint_response;
mod create_topic_response;
mod list_subscriptions_by_topic_response;
mod list_topics_response;
mod publish_batch_response;
mod read;
mod subscribe_response;

pub use create_endpoint_response::{CreateEndpointData, CreateEndpointResponse};
pub use create_topic_response::{CreateTopicData, CreateTopicResponse};
pub use list_subscriptions_by_topic_response::{
    ListSubscriptionsByTopicData, ListSubscriptionsByTopicResponse,
};
pub use list_topics_response::{ListTopicsData, ListTopicsResponse};
pub use publish_batch_response::{PublishBatchData, PublishBatchResponse};
pub use subscribe_response::{SubscribeData, SubscribeResponse};

use php2rs_async_aws_core::exception::{Error, Result};
use php2rs_async_aws_core::result::{LazyResult, MockableResult, ResultBase};
use php2rs_async_aws_core::xml;

/// The fields of `PublishResponse`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PublishData {
    /// `MessageId`.
    pub message_id: Option<String>,
    /// `SequenceNumber`.
    pub sequence_number: Option<String>,
}

/// `PublishResponse`.
#[derive(Debug)]
pub struct PublishResponse(LazyResult<PublishData>);

/// `(null !== $v = $data->Name[0]) ? (string) $v : null`.
fn optional_text(element: &xml::Element<'_>, name: &str) -> Option<String> {
    let child = element.child(name);
    child.exists().then(|| child.text())
}

impl PublishResponse {
    /// The `Result` part.
    #[must_use]
    pub const fn base(&self) -> &ResultBase {
        self.0.base()
    }

    fn data(&self) -> Result<&PublishData> {
        self.0.data(|response| {
            let content = response.get_content()?;
            let document = xml::parse(content.as_bytes()).map_err(Error::runtime)?;
            let data = xml::Element::root(&document).child("PublishResult");
            Ok(PublishData {
                message_id: optional_text(&data, "MessageId"),
                sequence_number: optional_text(&data, "SequenceNumber"),
            })
        })
    }

    /// `getMessageId()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_message_id(&self) -> Result<Option<String>> {
        Ok(self.data()?.message_id.clone())
    }

    /// `getSequenceNumber()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_sequence_number(&self) -> Result<Option<String>> {
        Ok(self.data()?.sequence_number.clone())
    }
}

impl MockableResult for PublishResponse {
    type Data = PublishData;

    const CLASS: &'static str = "AsyncAws\\Sns\\Result\\PublishResponse";

    fn from_lazy(lazy: LazyResult<PublishData>) -> Self {
        Self(lazy)
    }
}
