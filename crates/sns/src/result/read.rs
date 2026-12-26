//! The value objects of the results, read from a response: what the
//! `populateResult*()` methods that every result class repeats do.
//!
//! Upstream: none

use php2rs_async_aws_core::json;
use php2rs_async_aws_core::xml::{self, Element};
use php2rs_compatibility_tools::value::Value;

use crate::value_object::{BatchResultErrorEntry, PublishBatchResultEntry, Subscription, Topic};

/// `populateResultBatchResultErrorEntry()`.
pub(super) fn batch_result_error_entry(xml: &Element<'_>) -> BatchResultErrorEntry {
    BatchResultErrorEntry {
        id: xml.child("Id").text(),
        code: xml.child("Code").text(),
        message: xml::text(xml, "Message"),
        sender_fault: json::is_true(&Value::from(xml.child("SenderFault").text())),
    }
}

/// `populateResultPublishBatchResultEntry()`.
pub(super) fn publish_batch_result_entry(xml: &Element<'_>) -> PublishBatchResultEntry {
    PublishBatchResultEntry {
        id: xml::text(xml, "Id"),
        message_id: xml::text(xml, "MessageId"),
        sequence_number: xml::text(xml, "SequenceNumber"),
    }
}

/// `populateResultSubscription()`.
pub(super) fn subscription(xml: &Element<'_>) -> Subscription {
    Subscription {
        subscription_arn: xml::text(xml, "SubscriptionArn"),
        owner: xml::text(xml, "Owner"),
        protocol: xml::text(xml, "Protocol"),
        endpoint: xml::text(xml, "Endpoint"),
        topic_arn: xml::text(xml, "TopicArn"),
    }
}

/// `populateResultTopic()`.
pub(super) fn topic(xml: &Element<'_>) -> Topic {
    Topic {
        topic_arn: xml::text(xml, "TopicArn"),
    }
}
