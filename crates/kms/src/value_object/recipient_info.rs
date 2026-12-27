//! `RecipientInfo`.
//!
//! Upstream: async-aws/kms src/ValueObject/RecipientInfo.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::payload::{self, Enum};
use php2rs_compatibility_tools::value::{Key, PhpArray};

use crate::enums::key_encryption_mechanism;

/// `RecipientInfo`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecipientInfo {
    /// `KeyEncryptionAlgorithm`.
    pub key_encryption_algorithm: Option<String>,
    /// `AttestationDocument`.
    pub attestation_document: Option<Vec<u8>>,
}

impl RecipientInfo {
    const CLASS: &'static str = "AsyncAws\\Kms\\ValueObject\\RecipientInfo";

    /// `getAttestationDocument()`.
    #[must_use]
    pub fn get_attestation_document(&self) -> Option<&[u8]> {
        self.attestation_document.as_deref()
    }

    /// `getKeyEncryptionAlgorithm()`.
    #[must_use]
    pub fn get_key_encryption_algorithm(&self) -> Option<&str> {
        self.key_encryption_algorithm.as_deref()
    }

    /// `requestBody()`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for a name that an enum does not know.
    pub fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        if let Some(value) = &self.key_encryption_algorithm {
            body.insert(
                Key::from("KeyEncryptionAlgorithm"),
                payload::enumeration(
                    value,
                    "KeyEncryptionAlgorithm",
                    Self::CLASS,
                    Enum {
                        name: "KeyEncryptionMechanism",
                        exists: key_encryption_mechanism::exists,
                    },
                )?,
            );
        }
        if let Some(value) = &self.attestation_document {
            body.insert(Key::from("AttestationDocument"), payload::base64(value));
        }
        Ok(body)
    }
}
