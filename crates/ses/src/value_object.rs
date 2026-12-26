//! The SES value objects `SendEmail` sends.
//!
//! Upstream: async-aws/ses src/ValueObject/Body.php src/ValueObject/Content.php src/ValueObject/Destination.php src/ValueObject/ListManagementOptions.php src/ValueObject/MessageHeader.php src/ValueObject/MessageTag.php src/ValueObject/RawMessage.php

mod attachment;
mod configuration_overrides;
mod dkim_attributes;
mod dkim_signing_attributes;
mod email_content;
mod email_template_content;
mod mail_from_attributes;
mod message;
mod soa_record;
mod suppressed_destination;
mod suppressed_destination_attributes;
mod tag;
mod template;
mod tracking_configuration_overrides;
mod verification_info;

pub use attachment::Attachment;
pub use configuration_overrides::ConfigurationOverrides;
pub use dkim_attributes::DkimAttributes;
pub use dkim_signing_attributes::DkimSigningAttributes;
pub use email_content::EmailContent;
pub use email_template_content::EmailTemplateContent;
pub use mail_from_attributes::MailFromAttributes;
pub use message::Message;
pub use soa_record::SoaRecord;
pub use suppressed_destination::SuppressedDestination;
pub use suppressed_destination_attributes::SuppressedDestinationAttributes;
pub use tag::Tag;
pub use template::Template;
pub use tracking_configuration_overrides::TrackingConfigurationOverrides;
pub use verification_info::VerificationInfo;

use php2rs_compatibility_tools::value::{PhpArray, Value, base64};

/// A list of strings.
pub(crate) fn string_list(values: &[String]) -> Value {
    Value::Array(PhpArray::list(
        values.iter().map(|value| Value::from(value.as_str())),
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

    /// `getBccAddresses()`.
    #[must_use]
    pub fn get_bcc_addresses(&self) -> &[String] {
        self.bcc_addresses.as_deref().unwrap_or_default()
    }

    /// `getCcAddresses()`.
    #[must_use]
    pub fn get_cc_addresses(&self) -> &[String] {
        self.cc_addresses.as_deref().unwrap_or_default()
    }

    /// `getToAddresses()`.
    #[must_use]
    pub fn get_to_addresses(&self) -> &[String] {
        self.to_addresses.as_deref().unwrap_or_default()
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

    /// `getCharset()`.
    #[must_use]
    pub fn get_charset(&self) -> Option<&str> {
        self.charset.as_deref()
    }

    /// `getData()`.
    #[must_use]
    pub fn get_data(&self) -> &str {
        &self.data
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

    /// `getHtml()`.
    #[must_use]
    pub const fn get_html(&self) -> Option<&Content> {
        self.html.as_ref()
    }

    /// `getText()`.
    #[must_use]
    pub const fn get_text(&self) -> Option<&Content> {
        self.text.as_ref()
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

    /// `getName()`.
    #[must_use]
    pub fn get_name(&self) -> &str {
        &self.name
    }

    /// `getValue()`.
    #[must_use]
    pub fn get_value(&self) -> &str {
        &self.value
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

    /// `getData()`.
    #[must_use]
    pub fn get_data(&self) -> &[u8] {
        &self.data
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

    /// `getName()`.
    #[must_use]
    pub fn get_name(&self) -> &str {
        &self.name
    }

    /// `getValue()`.
    #[must_use]
    pub fn get_value(&self) -> &str {
        &self.value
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

    /// `getContactListName()`.
    #[must_use]
    pub fn get_contact_list_name(&self) -> &str {
        &self.contact_list_name
    }

    /// `getTopicName()`.
    #[must_use]
    pub fn get_topic_name(&self) -> Option<&str> {
        self.topic_name.as_deref()
    }
}
