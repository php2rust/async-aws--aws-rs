//! The SQS enums: the names an input accepts, and `UNKNOWN_TO_SDK` for a
//! name a result does not know. Upstream's `Enum\` namespace (`enum` is a
//! Rust keyword).
//!
//! Upstream: async-aws/sqs src/Enum/MessageSystemAttributeName.php src/Enum/MessageSystemAttributeNameForSends.php src/Enum/QueueAttributeName.php

/// `MessageSystemAttributeName`.
pub mod message_system_attribute_name {
    /// `ALL`.
    pub const ALL: &str = "All";
    /// `APPROXIMATE_FIRST_RECEIVE_TIMESTAMP`.
    pub const APPROXIMATE_FIRST_RECEIVE_TIMESTAMP: &str = "ApproximateFirstReceiveTimestamp";
    /// `APPROXIMATE_RECEIVE_COUNT`.
    pub const APPROXIMATE_RECEIVE_COUNT: &str = "ApproximateReceiveCount";
    /// `AWSTRACE_HEADER`.
    pub const AWSTRACE_HEADER: &str = "AWSTraceHeader";
    /// `DEAD_LETTER_QUEUE_SOURCE_ARN`.
    pub const DEAD_LETTER_QUEUE_SOURCE_ARN: &str = "DeadLetterQueueSourceArn";
    /// `MESSAGE_DEDUPLICATION_ID`.
    pub const MESSAGE_DEDUPLICATION_ID: &str = "MessageDeduplicationId";
    /// `MESSAGE_GROUP_ID`.
    pub const MESSAGE_GROUP_ID: &str = "MessageGroupId";
    /// `SENDER_ID`.
    pub const SENDER_ID: &str = "SenderId";
    /// `SENT_TIMESTAMP`.
    pub const SENT_TIMESTAMP: &str = "SentTimestamp";
    /// `SEQUENCE_NUMBER`.
    pub const SEQUENCE_NUMBER: &str = "SequenceNumber";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [
            ALL,
            APPROXIMATE_FIRST_RECEIVE_TIMESTAMP,
            APPROXIMATE_RECEIVE_COUNT,
            AWSTRACE_HEADER,
            DEAD_LETTER_QUEUE_SOURCE_ARN,
            MESSAGE_DEDUPLICATION_ID,
            MESSAGE_GROUP_ID,
            SENDER_ID,
            SENT_TIMESTAMP,
            SEQUENCE_NUMBER,
        ]
        .contains(&value)
    }
}

/// `MessageSystemAttributeNameForSends`.
pub mod message_system_attribute_name_for_sends {
    /// `AWSTRACE_HEADER`.
    pub const AWSTRACE_HEADER: &str = "AWSTraceHeader";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        value == AWSTRACE_HEADER
    }
}

/// `QueueAttributeName`.
pub mod queue_attribute_name {
    /// `ALL`.
    pub const ALL: &str = "All";
    /// `APPROXIMATE_NUMBER_OF_MESSAGES`.
    pub const APPROXIMATE_NUMBER_OF_MESSAGES: &str = "ApproximateNumberOfMessages";
    /// `APPROXIMATE_NUMBER_OF_MESSAGES_DELAYED`.
    pub const APPROXIMATE_NUMBER_OF_MESSAGES_DELAYED: &str = "ApproximateNumberOfMessagesDelayed";
    /// `APPROXIMATE_NUMBER_OF_MESSAGES_NOT_VISIBLE`.
    pub const APPROXIMATE_NUMBER_OF_MESSAGES_NOT_VISIBLE: &str =
        "ApproximateNumberOfMessagesNotVisible";
    /// `CONTENT_BASED_DEDUPLICATION`.
    pub const CONTENT_BASED_DEDUPLICATION: &str = "ContentBasedDeduplication";
    /// `CREATED_TIMESTAMP`.
    pub const CREATED_TIMESTAMP: &str = "CreatedTimestamp";
    /// `DEDUPLICATION_SCOPE`.
    pub const DEDUPLICATION_SCOPE: &str = "DeduplicationScope";
    /// `DELAY_SECONDS`.
    pub const DELAY_SECONDS: &str = "DelaySeconds";
    /// `FIFO_QUEUE`.
    pub const FIFO_QUEUE: &str = "FifoQueue";
    /// `FIFO_THROUGHPUT_LIMIT`.
    pub const FIFO_THROUGHPUT_LIMIT: &str = "FifoThroughputLimit";
    /// `KMS_DATA_KEY_REUSE_PERIOD_SECONDS`.
    pub const KMS_DATA_KEY_REUSE_PERIOD_SECONDS: &str = "KmsDataKeyReusePeriodSeconds";
    /// `KMS_MASTER_KEY_ID`.
    pub const KMS_MASTER_KEY_ID: &str = "KmsMasterKeyId";
    /// `LAST_MODIFIED_TIMESTAMP`.
    pub const LAST_MODIFIED_TIMESTAMP: &str = "LastModifiedTimestamp";
    /// `MAXIMUM_MESSAGE_SIZE`.
    pub const MAXIMUM_MESSAGE_SIZE: &str = "MaximumMessageSize";
    /// `MESSAGE_RETENTION_PERIOD`.
    pub const MESSAGE_RETENTION_PERIOD: &str = "MessageRetentionPeriod";
    /// `POLICY`.
    pub const POLICY: &str = "Policy";
    /// `QUEUE_ARN`.
    pub const QUEUE_ARN: &str = "QueueArn";
    /// `RECEIVE_MESSAGE_WAIT_TIME_SECONDS`.
    pub const RECEIVE_MESSAGE_WAIT_TIME_SECONDS: &str = "ReceiveMessageWaitTimeSeconds";
    /// `REDRIVE_ALLOW_POLICY`.
    pub const REDRIVE_ALLOW_POLICY: &str = "RedriveAllowPolicy";
    /// `REDRIVE_POLICY`.
    pub const REDRIVE_POLICY: &str = "RedrivePolicy";
    /// `SQS_MANAGED_SSE_ENABLED`.
    pub const SQS_MANAGED_SSE_ENABLED: &str = "SqsManagedSseEnabled";
    /// `VISIBILITY_TIMEOUT`.
    pub const VISIBILITY_TIMEOUT: &str = "VisibilityTimeout";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [
            ALL,
            APPROXIMATE_NUMBER_OF_MESSAGES,
            APPROXIMATE_NUMBER_OF_MESSAGES_DELAYED,
            APPROXIMATE_NUMBER_OF_MESSAGES_NOT_VISIBLE,
            CONTENT_BASED_DEDUPLICATION,
            CREATED_TIMESTAMP,
            DEDUPLICATION_SCOPE,
            DELAY_SECONDS,
            FIFO_QUEUE,
            FIFO_THROUGHPUT_LIMIT,
            KMS_DATA_KEY_REUSE_PERIOD_SECONDS,
            KMS_MASTER_KEY_ID,
            LAST_MODIFIED_TIMESTAMP,
            MAXIMUM_MESSAGE_SIZE,
            MESSAGE_RETENTION_PERIOD,
            POLICY,
            QUEUE_ARN,
            RECEIVE_MESSAGE_WAIT_TIME_SECONDS,
            REDRIVE_ALLOW_POLICY,
            REDRIVE_POLICY,
            SQS_MANAGED_SSE_ENABLED,
            VISIBILITY_TIMEOUT,
        ]
        .contains(&value)
    }
}
