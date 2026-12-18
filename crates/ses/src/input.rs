//! The input of `SendEmail`: a `POST /v2/email/outbound-emails` request
//! with a JSON body.
//!
//! Upstream: async-aws/ses src/Input/SendEmailRequest.php

use async_aws_core::exception::{Error, Result};
use async_aws_core::input::Input;
use async_aws_core::request::{Request, json_body};
use async_aws_core::stream;
use php_value::{PhpArray, Value};

use crate::value_object::{
    Destination, EmailContent, ListManagementOptions, MessageTag, string_list,
};

/// `SendEmailRequest`. `ConfigurationOverrides` is not ported.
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
    /// `Content` (required).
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
}

impl SendEmailRequest {
    const CLASS: &'static str = "AsyncAws\\Ses\\Input\\SendEmailRequest";

    /// `requestBody()`.
    fn request_body(&self) -> Result<PhpArray> {
        let mut payload = PhpArray::new();
        let string = |payload: &mut PhpArray, name: &str, value: Option<&String>| {
            if let Some(value) = value {
                payload.insert(name, Value::from(value.as_str()));
            }
        };
        string(
            &mut payload,
            "FromEmailAddress",
            self.from_email_address.as_ref(),
        );
        string(
            &mut payload,
            "FromEmailAddressIdentityArn",
            self.from_email_address_identity_arn.as_ref(),
        );
        if let Some(destination) = &self.destination {
            payload.insert("Destination", Value::Array(destination.request_body()));
        }
        if let Some(addresses) = &self.reply_to_addresses {
            payload.insert("ReplyToAddresses", string_list(addresses));
        }
        string(
            &mut payload,
            "FeedbackForwardingEmailAddress",
            self.feedback_forwarding_email_address.as_ref(),
        );
        string(
            &mut payload,
            "FeedbackForwardingEmailAddressIdentityArn",
            self.feedback_forwarding_email_address_identity_arn.as_ref(),
        );
        let content = self.content.as_ref().ok_or_else(|| {
            Error::invalid_argument(format!(
                "Missing parameter \"Content\" for \"{}\". The value cannot be null.",
                Self::CLASS
            ))
        })?;
        payload.insert("Content", Value::Array(content.request_body()));
        if let Some(tags) = &self.email_tags {
            payload.insert(
                "EmailTags",
                Value::Array(PhpArray::list(
                    tags.iter().map(|tag| Value::Array(tag.request_body())),
                )),
            );
        }
        string(
            &mut payload,
            "ConfigurationSetName",
            self.configuration_set_name.as_ref(),
        );
        string(&mut payload, "EndpointId", self.endpoint_id.as_ref());
        string(&mut payload, "TenantName", self.tenant_name.as_ref());
        if let Some(options) = &self.list_management_options {
            payload.insert(
                "ListManagementOptions",
                Value::Array(options.request_body()),
            );
        }
        Ok(payload)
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
