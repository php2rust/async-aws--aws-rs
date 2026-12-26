//! `EmailContent`.
//!
//! Upstream: async-aws/ses src/ValueObject/EmailContent.php

use php2rs_async_aws_core::exception::Result;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use super::{Message, RawMessage, Template};

/// `EmailContent`.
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
    /// `getRaw()`.
    #[must_use]
    pub const fn get_raw(&self) -> Option<&RawMessage> {
        self.raw.as_ref()
    }

    /// `getSimple()`.
    #[must_use]
    pub const fn get_simple(&self) -> Option<&Message> {
        self.simple.as_ref()
    }

    /// `getTemplate()`.
    #[must_use]
    pub const fn get_template(&self) -> Option<&Template> {
        self.template.as_ref()
    }

    /// `requestBody()`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for a name that an enum does not know.
    pub fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        if let Some(value) = &self.simple {
            body.insert(Key::from("Simple"), value.request_body().map(Value::Array)?);
        }
        if let Some(value) = &self.raw {
            body.insert(Key::from("Raw"), Value::Array(value.request_body()));
        }
        if let Some(value) = &self.template {
            body.insert(
                Key::from("Template"),
                value.request_body().map(Value::Array)?,
            );
        }
        Ok(body)
    }
}
