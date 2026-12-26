//! `Attachment`.
//!
//! Upstream: async-aws/ses src/ValueObject/Attachment.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::payload::{self, Enum};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use crate::enums::{attachment_content_disposition, attachment_content_transfer_encoding};

/// `Attachment`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Attachment {
    /// `RawContent`.
    pub raw_content: Vec<u8>,
    /// `ContentDisposition`.
    pub content_disposition: Option<String>,
    /// `FileName`.
    pub file_name: String,
    /// `ContentDescription`.
    pub content_description: Option<String>,
    /// `ContentId`.
    pub content_id: Option<String>,
    /// `ContentTransferEncoding`.
    pub content_transfer_encoding: Option<String>,
    /// `ContentType`.
    pub content_type: Option<String>,
}

impl Attachment {
    const CLASS: &'static str = "AsyncAws\\Ses\\ValueObject\\Attachment";

    /// `getContentDescription()`.
    #[must_use]
    pub fn get_content_description(&self) -> Option<&str> {
        self.content_description.as_deref()
    }

    /// `getContentDisposition()`.
    #[must_use]
    pub fn get_content_disposition(&self) -> Option<&str> {
        self.content_disposition.as_deref()
    }

    /// `getContentId()`.
    #[must_use]
    pub fn get_content_id(&self) -> Option<&str> {
        self.content_id.as_deref()
    }

    /// `getContentTransferEncoding()`.
    #[must_use]
    pub fn get_content_transfer_encoding(&self) -> Option<&str> {
        self.content_transfer_encoding.as_deref()
    }

    /// `getContentType()`.
    #[must_use]
    pub fn get_content_type(&self) -> Option<&str> {
        self.content_type.as_deref()
    }

    /// `getFileName()`.
    #[must_use]
    pub fn get_file_name(&self) -> &str {
        &self.file_name
    }

    /// `getRawContent()`.
    #[must_use]
    pub fn get_raw_content(&self) -> &[u8] {
        &self.raw_content
    }

    /// `requestBody()`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for a name that an enum does not know.
    pub fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        body.insert(Key::from("RawContent"), payload::base64(&self.raw_content));
        if let Some(value) = &self.content_disposition {
            body.insert(
                Key::from("ContentDisposition"),
                payload::enumeration(
                    value,
                    "ContentDisposition",
                    Self::CLASS,
                    Enum {
                        name: "AttachmentContentDisposition",
                        exists: attachment_content_disposition::exists,
                    },
                )?,
            );
        }
        body.insert(Key::from("FileName"), Value::from(self.file_name.as_str()));
        if let Some(value) = &self.content_description {
            body.insert(Key::from("ContentDescription"), Value::from(value.as_str()));
        }
        if let Some(value) = &self.content_id {
            body.insert(Key::from("ContentId"), Value::from(value.as_str()));
        }
        if let Some(value) = &self.content_transfer_encoding {
            body.insert(
                Key::from("ContentTransferEncoding"),
                payload::enumeration(
                    value,
                    "ContentTransferEncoding",
                    Self::CLASS,
                    Enum {
                        name: "AttachmentContentTransferEncoding",
                        exists: attachment_content_transfer_encoding::exists,
                    },
                )?,
            );
        }
        if let Some(value) = &self.content_type {
            body.insert(Key::from("ContentType"), Value::from(value.as_str()));
        }
        Ok(body)
    }
}
