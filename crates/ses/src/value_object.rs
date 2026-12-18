//! The SES value objects `SendEmail` sends. Only the fields the Symfony
//! mailer bridge can set are ported: attachments, `TemplateContent` and
//! `ConfigurationOverrides` are not.
//!
//! Upstream: async-aws/ses src/ValueObject/Body.php src/ValueObject/Content.php src/ValueObject/Destination.php src/ValueObject/EmailContent.php src/ValueObject/ListManagementOptions.php src/ValueObject/Message.php src/ValueObject/MessageHeader.php src/ValueObject/MessageTag.php src/ValueObject/RawMessage.php src/ValueObject/Template.php

use php_value::{PhpArray, Value, base64};

/// A list of strings.
pub(crate) fn string_list(values: &[String]) -> Value {
    Value::Array(PhpArray::list(
        values.iter().map(|value| Value::from(value.as_str())),
    ))
}

/// A list of value objects, each as its `requestBody()`.
fn body_list<T>(values: &[T], body: fn(&T) -> PhpArray) -> Value {
    Value::Array(PhpArray::list(
        values.iter().map(|value| Value::Array(body(value))),
    ))
}

/// `Destination`: the recipients of an email.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[expect(
    clippy::struct_field_names,
    reason = "the fields keep the upstream names ToAddresses, CcAddresses and BccAddresses"
)]
pub struct Destination {
    /// `ToAddresses`.
    pub to_addresses: Option<Vec<String>>,
    /// `CcAddresses`.
    pub cc_addresses: Option<Vec<String>>,
    /// `BccAddresses`.
    pub bcc_addresses: Option<Vec<String>>,
}

impl Destination {
    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut payload = PhpArray::new();
        if let Some(values) = &self.to_addresses {
            payload.insert("ToAddresses", string_list(values));
        }
        if let Some(values) = &self.cc_addresses {
            payload.insert("CcAddresses", string_list(values));
        }
        if let Some(values) = &self.bcc_addresses {
            payload.insert("BccAddresses", string_list(values));
        }
        payload
    }
}

/// `Content`: a text and its character set.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Content {
    /// `Data` (required).
    pub data: String,
    /// `Charset`.
    pub charset: Option<String>,
}

impl Content {
    /// `new Content(['Data' => $data])`.
    #[must_use]
    pub fn new(data: impl Into<String>) -> Self {
        Self {
            data: data.into(),
            charset: None,
        }
    }

    /// `new Content(['Data' => $data, 'Charset' => $charset])`.
    #[must_use]
    pub fn with_charset(data: impl Into<String>, charset: impl Into<String>) -> Self {
        Self {
            data: data.into(),
            charset: Some(charset.into()),
        }
    }

    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut payload = PhpArray::new();
        payload.insert("Data", Value::from(self.data.as_str()));
        if let Some(charset) = &self.charset {
            payload.insert("Charset", Value::from(charset.as_str()));
        }
        payload
    }
}

/// `Body`: the text and HTML parts of a simple message.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Body {
    /// `Text`.
    pub text: Option<Content>,
    /// `Html`.
    pub html: Option<Content>,
}

impl Body {
    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut payload = PhpArray::new();
        if let Some(text) = &self.text {
            payload.insert("Text", Value::Array(text.request_body()));
        }
        if let Some(html) = &self.html {
            payload.insert("Html", Value::Array(html.request_body()));
        }
        payload
    }
}

/// `MessageHeader`: a custom header of a simple or template message.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MessageHeader {
    /// `Name` (required).
    pub name: String,
    /// `Value` (required).
    pub value: String,
}

impl MessageHeader {
    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut payload = PhpArray::new();
        payload.insert("Name", Value::from(self.name.as_str()));
        payload.insert("Value", Value::from(self.value.as_str()));
        payload
    }
}

/// `Message`: a simple message, which SES formats.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Message {
    /// `Subject` (required).
    pub subject: Content,
    /// `Body` (required).
    pub body: Body,
    /// `Headers`.
    pub headers: Option<Vec<MessageHeader>>,
}

impl Message {
    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut payload = PhpArray::new();
        payload.insert("Subject", Value::Array(self.subject.request_body()));
        payload.insert("Body", Value::Array(self.body.request_body()));
        if let Some(headers) = &self.headers {
            payload.insert("Headers", body_list(headers, MessageHeader::request_body));
        }
        payload
    }
}

/// `RawMessage`: a complete MIME message.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RawMessage {
    /// `Data` (required): the raw bytes, base64 on the wire.
    pub data: Vec<u8>,
}

impl RawMessage {
    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut payload = PhpArray::new();
        payload.insert("Data", Value::from(base64::encode(&self.data)));
        payload
    }
}

/// `Template`: a message built from a stored template.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[expect(
    clippy::struct_field_names,
    reason = "the fields keep the upstream names TemplateName, TemplateArn and TemplateData"
)]
pub struct Template {
    /// `TemplateName`.
    pub template_name: Option<String>,
    /// `TemplateArn`.
    pub template_arn: Option<String>,
    /// `TemplateData`: the JSON object of the replacement values.
    pub template_data: Option<String>,
    /// `Headers`.
    pub headers: Option<Vec<MessageHeader>>,
}

impl Template {
    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut payload = PhpArray::new();
        if let Some(name) = &self.template_name {
            payload.insert("TemplateName", Value::from(name.as_str()));
        }
        if let Some(arn) = &self.template_arn {
            payload.insert("TemplateArn", Value::from(arn.as_str()));
        }
        if let Some(data) = &self.template_data {
            payload.insert("TemplateData", Value::from(data.as_str()));
        }
        if let Some(headers) = &self.headers {
            payload.insert("Headers", body_list(headers, MessageHeader::request_body));
        }
        payload
    }
}

/// `EmailContent`: a simple, raw or template message.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EmailContent {
    /// `Simple`.
    pub simple: Option<Message>,
    /// `Raw`.
    pub raw: Option<RawMessage>,
    /// `Template`.
    pub template: Option<Template>,
}

impl EmailContent {
    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut payload = PhpArray::new();
        if let Some(simple) = &self.simple {
            payload.insert("Simple", Value::Array(simple.request_body()));
        }
        if let Some(raw) = &self.raw {
            payload.insert("Raw", Value::Array(raw.request_body()));
        }
        if let Some(template) = &self.template {
            payload.insert("Template", Value::Array(template.request_body()));
        }
        payload
    }
}

/// `MessageTag`: a name and value that SES adds to the sending events.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MessageTag {
    /// `Name` (required).
    pub name: String,
    /// `Value` (required).
    pub value: String,
}

impl MessageTag {
    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut payload = PhpArray::new();
        payload.insert("Name", Value::from(self.name.as_str()));
        payload.insert("Value", Value::from(self.value.as_str()));
        payload
    }
}

/// `ListManagementOptions`: the contact list and topic of an email.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListManagementOptions {
    /// `ContactListName` (required).
    pub contact_list_name: String,
    /// `TopicName`.
    pub topic_name: Option<String>,
}

impl ListManagementOptions {
    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut payload = PhpArray::new();
        payload.insert(
            "ContactListName",
            Value::from(self.contact_list_name.as_str()),
        );
        if let Some(topic) = &self.topic_name {
            payload.insert("TopicName", Value::from(topic.as_str()));
        }
        payload
    }
}
