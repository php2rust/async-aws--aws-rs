//! `Template`.
//!
//! Upstream: async-aws/ses src/ValueObject/Template.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::payload;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use super::{Attachment, EmailTemplateContent, MessageHeader};

/// `Template`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[expect(
    clippy::struct_field_names,
    reason = "the fields keep the upstream names"
)]
pub struct Template {
    /// `TemplateName`.
    pub template_name: Option<String>,
    /// `TemplateArn`.
    pub template_arn: Option<String>,
    /// `TemplateContent`.
    pub template_content: Option<EmailTemplateContent>,
    /// `TemplateData`.
    pub template_data: Option<String>,
    /// `Headers`.
    pub headers: Option<Vec<MessageHeader>>,
    /// `Attachments`.
    pub attachments: Option<Vec<Attachment>>,
}

impl Template {
    /// `getAttachments()`.
    #[must_use]
    pub fn get_attachments(&self) -> &[Attachment] {
        self.attachments.as_deref().unwrap_or_default()
    }

    /// `getHeaders()`.
    #[must_use]
    pub fn get_headers(&self) -> &[MessageHeader] {
        self.headers.as_deref().unwrap_or_default()
    }

    /// `getTemplateArn()`.
    #[must_use]
    pub fn get_template_arn(&self) -> Option<&str> {
        self.template_arn.as_deref()
    }

    /// `getTemplateContent()`.
    #[must_use]
    pub const fn get_template_content(&self) -> Option<&EmailTemplateContent> {
        self.template_content.as_ref()
    }

    /// `getTemplateData()`.
    #[must_use]
    pub fn get_template_data(&self) -> Option<&str> {
        self.template_data.as_deref()
    }

    /// `getTemplateName()`.
    #[must_use]
    pub fn get_template_name(&self) -> Option<&str> {
        self.template_name.as_deref()
    }

    /// `requestBody()`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for a name that an enum does not know.
    pub fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        if let Some(value) = &self.template_name {
            body.insert(Key::from("TemplateName"), Value::from(value.as_str()));
        }
        if let Some(value) = &self.template_arn {
            body.insert(Key::from("TemplateArn"), Value::from(value.as_str()));
        }
        if let Some(value) = &self.template_content {
            body.insert(
                Key::from("TemplateContent"),
                Value::Array(value.request_body()),
            );
        }
        if let Some(value) = &self.template_data {
            body.insert(Key::from("TemplateData"), Value::from(value.as_str()));
        }
        if let Some(value) = &self.headers {
            body.insert(
                Key::from("Headers"),
                payload::list_of(value, |value| Value::Array(value.request_body())),
            );
        }
        if let Some(value) = &self.attachments {
            body.insert(
                Key::from("Attachments"),
                payload::list(value, |value| value.request_body().map(Value::Array))?,
            );
        }
        Ok(body)
    }
}
