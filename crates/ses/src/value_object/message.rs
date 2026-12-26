//! `Message`.
//!
//! Upstream: async-aws/ses src/ValueObject/Message.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::payload;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use super::{Attachment, Body, Content, MessageHeader};

/// `Message`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Message {
    /// `Subject`.
    pub subject: Content,
    /// `Body`.
    pub body: Body,
    /// `Headers`.
    pub headers: Option<Vec<MessageHeader>>,
    /// `Attachments`.
    pub attachments: Option<Vec<Attachment>>,
}

impl Message {
    /// `getAttachments()`.
    #[must_use]
    pub fn get_attachments(&self) -> &[Attachment] {
        self.attachments.as_deref().unwrap_or_default()
    }

    /// `getBody()`.
    #[must_use]
    pub const fn get_body(&self) -> &Body {
        &self.body
    }

    /// `getHeaders()`.
    #[must_use]
    pub fn get_headers(&self) -> &[MessageHeader] {
        self.headers.as_deref().unwrap_or_default()
    }

    /// `getSubject()`.
    #[must_use]
    pub const fn get_subject(&self) -> &Content {
        &self.subject
    }

    /// `requestBody()`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for a name that an enum does not know.
    pub fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        body.insert(
            Key::from("Subject"),
            Value::Array(self.subject.request_body()),
        );
        body.insert(Key::from("Body"), Value::Array(self.body.request_body()));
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
