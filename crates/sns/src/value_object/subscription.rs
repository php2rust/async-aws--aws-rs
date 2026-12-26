//! `Subscription`.
//!
//! Upstream: async-aws/sns src/ValueObject/Subscription.php

/// `Subscription`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[expect(
    clippy::struct_field_names,
    reason = "the fields keep the upstream names"
)]
pub struct Subscription {
    /// `SubscriptionArn`.
    pub subscription_arn: Option<String>,
    /// `Owner`.
    pub owner: Option<String>,
    /// `Protocol`.
    pub protocol: Option<String>,
    /// `Endpoint`.
    pub endpoint: Option<String>,
    /// `TopicArn`.
    pub topic_arn: Option<String>,
}

impl Subscription {
    /// `getEndpoint()`.
    #[must_use]
    pub fn get_endpoint(&self) -> Option<&str> {
        self.endpoint.as_deref()
    }

    /// `getOwner()`.
    #[must_use]
    pub fn get_owner(&self) -> Option<&str> {
        self.owner.as_deref()
    }

    /// `getProtocol()`.
    #[must_use]
    pub fn get_protocol(&self) -> Option<&str> {
        self.protocol.as_deref()
    }

    /// `getSubscriptionArn()`.
    #[must_use]
    pub fn get_subscription_arn(&self) -> Option<&str> {
        self.subscription_arn.as_deref()
    }

    /// `getTopicArn()`.
    #[must_use]
    pub fn get_topic_arn(&self) -> Option<&str> {
        self.topic_arn.as_deref()
    }
}
