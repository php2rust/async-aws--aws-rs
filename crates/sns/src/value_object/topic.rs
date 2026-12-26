//! `Topic`.
//!
//! Upstream: async-aws/sns src/ValueObject/Topic.php

/// `Topic`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Topic {
    /// `TopicArn`.
    pub topic_arn: Option<String>,
}

impl Topic {
    /// `getTopicArn()`.
    #[must_use]
    pub fn get_topic_arn(&self) -> Option<&str> {
        self.topic_arn.as_deref()
    }
}
