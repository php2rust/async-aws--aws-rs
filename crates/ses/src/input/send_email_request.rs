//! The input of `SendEmail`.
//!
//! Upstream: async-aws/ses src/Input/SendEmailRequest.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload;
use php2rs_async_aws_core::request::{Request, json_body};
use php2rs_async_aws_core::stream;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use crate::value_object::{
    ConfigurationOverrides, Destination, EmailContent, ListManagementOptions, MessageTag,
};

/// `SendEmailRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SendEmailRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `FromEmailAddress`.
    pub from_email_address: Option<String>,
    /// `FromEmailAddressIdentityArn`.
    pub from_email_address_identity_arn: Option<String>,
    /// `Destination`.
    pub destination: Option<Destination>,
    /// `ReplyToAddresses`.
    pub reply_to_addresses: Option<Vec<String>>,
    /// `FeedbackForwardingEmailAddress`.
    pub feedback_forwarding_email_address: Option<String>,
    /// `FeedbackForwardingEmailAddressIdentityArn`.
    pub feedback_forwarding_email_address_identity_arn: Option<String>,
    /// `Content`.
    pub content: Option<EmailContent>,
    /// `EmailTags`.
    pub email_tags: Option<Vec<MessageTag>>,
    /// `ConfigurationSetName`.
    pub configuration_set_name: Option<String>,
    /// `EndpointId`.
    pub endpoint_id: Option<String>,
    /// `TenantName`.
    pub tenant_name: Option<String>,
    /// `ListManagementOptions`.
    pub list_management_options: Option<ListManagementOptions>,
    /// `ConfigurationOverrides`.
    pub configuration_overrides: Option<ConfigurationOverrides>,
}

impl SendEmailRequest {
    const CLASS: &'static str = "AsyncAws\\Ses\\Input\\SendEmailRequest";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        if let Some(value) = &self.from_email_address {
            body.insert(Key::from("FromEmailAddress"), Value::from(value.as_str()));
        }
        if let Some(value) = &self.from_email_address_identity_arn {
            body.insert(
                Key::from("FromEmailAddressIdentityArn"),
                Value::from(value.as_str()),
            );
        }
        if let Some(value) = &self.destination {
            body.insert(Key::from("Destination"), Value::Array(value.request_body()));
        }
        if let Some(value) = &self.reply_to_addresses {
            body.insert(Key::from("ReplyToAddresses"), payload::strings(value));
        }
        if let Some(value) = &self.feedback_forwarding_email_address {
            body.insert(
                Key::from("FeedbackForwardingEmailAddress"),
                Value::from(value.as_str()),
            );
        }
        if let Some(value) = &self.feedback_forwarding_email_address_identity_arn {
            body.insert(
                Key::from("FeedbackForwardingEmailAddressIdentityArn"),
                Value::from(value.as_str()),
            );
        }
        let value = payload::required(self.content.as_ref(), "Content", Self::CLASS)?;
        body.insert(
            Key::from("Content"),
            value.request_body().map(Value::Array)?,
        );
        if let Some(value) = &self.email_tags {
            body.insert(
                Key::from("EmailTags"),
                payload::list_of(value, |value| Value::Array(value.request_body())),
            );
        }
        if let Some(value) = &self.configuration_set_name {
            body.insert(
                Key::from("ConfigurationSetName"),
                Value::from(value.as_str()),
            );
        }
        if let Some(value) = &self.endpoint_id {
            body.insert(Key::from("EndpointId"), Value::from(value.as_str()));
        }
        if let Some(value) = &self.tenant_name {
            body.insert(Key::from("TenantName"), Value::from(value.as_str()));
        }
        if let Some(value) = &self.list_management_options {
            body.insert(
                Key::from("ListManagementOptions"),
                Value::Array(value.request_body()),
            );
        }
        if let Some(value) = &self.configuration_overrides {
            body.insert(
                Key::from("ConfigurationOverrides"),
                value.request_body().map(Value::Array)?,
            );
        }
        Ok(body)
    }
}

impl Input for SendEmailRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        let body = json_body(&self.request_body()?)?;
        Ok(Request::new(
            "POST",
            "/v2/email/outbound-emails",
            Vec::new(),
            vec![
                ("Content-Type".to_owned(), "application/json".to_owned()),
                ("Accept".to_owned(), "application/json".to_owned()),
            ],
            stream::create(Some(body.as_bytes())),
            "",
        ))
    }
}
