//! `DkimSigningAttributes`.
//!
//! Upstream: async-aws/ses src/ValueObject/DkimSigningAttributes.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::payload::{self, Enum};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use crate::enums::{dkim_signing_attributes_origin, dkim_signing_key_length};

/// `DkimSigningAttributes`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DkimSigningAttributes {
    /// `DomainSigningSelector`.
    pub domain_signing_selector: Option<String>,
    /// `DomainSigningPrivateKey`.
    pub domain_signing_private_key: Option<String>,
    /// `NextSigningKeyLength`.
    pub next_signing_key_length: Option<String>,
    /// `DomainSigningAttributesOrigin`.
    pub domain_signing_attributes_origin: Option<String>,
}

impl DkimSigningAttributes {
    const CLASS: &'static str = "AsyncAws\\Ses\\ValueObject\\DkimSigningAttributes";

    /// `getDomainSigningAttributesOrigin()`.
    #[must_use]
    pub fn get_domain_signing_attributes_origin(&self) -> Option<&str> {
        self.domain_signing_attributes_origin.as_deref()
    }

    /// `getDomainSigningPrivateKey()`.
    #[must_use]
    pub fn get_domain_signing_private_key(&self) -> Option<&str> {
        self.domain_signing_private_key.as_deref()
    }

    /// `getDomainSigningSelector()`.
    #[must_use]
    pub fn get_domain_signing_selector(&self) -> Option<&str> {
        self.domain_signing_selector.as_deref()
    }

    /// `getNextSigningKeyLength()`.
    #[must_use]
    pub fn get_next_signing_key_length(&self) -> Option<&str> {
        self.next_signing_key_length.as_deref()
    }

    /// `requestBody()`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for a name that an enum does not know.
    pub fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        if let Some(value) = &self.domain_signing_selector {
            body.insert(
                Key::from("DomainSigningSelector"),
                Value::from(value.as_str()),
            );
        }
        if let Some(value) = &self.domain_signing_private_key {
            body.insert(
                Key::from("DomainSigningPrivateKey"),
                Value::from(value.as_str()),
            );
        }
        if let Some(value) = &self.next_signing_key_length {
            body.insert(
                Key::from("NextSigningKeyLength"),
                payload::enumeration(
                    value,
                    "NextSigningKeyLength",
                    Self::CLASS,
                    Enum {
                        name: "DkimSigningKeyLength",
                        exists: dkim_signing_key_length::exists,
                    },
                )?,
            );
        }
        if let Some(value) = &self.domain_signing_attributes_origin {
            body.insert(
                Key::from("DomainSigningAttributesOrigin"),
                payload::enumeration(
                    value,
                    "DomainSigningAttributesOrigin",
                    Self::CLASS,
                    Enum {
                        name: "DkimSigningAttributesOrigin",
                        exists: dkim_signing_attributes_origin::exists,
                    },
                )?,
            );
        }
        Ok(body)
    }
}
