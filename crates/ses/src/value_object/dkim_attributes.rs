//! `DkimAttributes`.
//!
//! Upstream: async-aws/ses src/ValueObject/DkimAttributes.php

use php2rs_compatibility_tools::date::DateTimeImmutable;

/// `DkimAttributes`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DkimAttributes {
    /// `SigningEnabled`.
    pub signing_enabled: Option<bool>,
    /// `Status`.
    pub status: Option<String>,
    /// `Tokens`.
    pub tokens: Option<Vec<String>>,
    /// `SigningHostedZone`.
    pub signing_hosted_zone: Option<String>,
    /// `SigningAttributesOrigin`.
    pub signing_attributes_origin: Option<String>,
    /// `NextSigningKeyLength`.
    pub next_signing_key_length: Option<String>,
    /// `CurrentSigningKeyLength`.
    pub current_signing_key_length: Option<String>,
    /// `LastKeyGenerationTimestamp`.
    pub last_key_generation_timestamp: Option<DateTimeImmutable>,
}

impl DkimAttributes {
    /// `getCurrentSigningKeyLength()`.
    #[must_use]
    pub fn get_current_signing_key_length(&self) -> Option<&str> {
        self.current_signing_key_length.as_deref()
    }

    /// `getLastKeyGenerationTimestamp()`.
    #[must_use]
    pub const fn get_last_key_generation_timestamp(&self) -> Option<&DateTimeImmutable> {
        self.last_key_generation_timestamp.as_ref()
    }

    /// `getNextSigningKeyLength()`.
    #[must_use]
    pub fn get_next_signing_key_length(&self) -> Option<&str> {
        self.next_signing_key_length.as_deref()
    }

    /// `getSigningAttributesOrigin()`.
    #[must_use]
    pub fn get_signing_attributes_origin(&self) -> Option<&str> {
        self.signing_attributes_origin.as_deref()
    }

    /// `getSigningEnabled()`.
    #[must_use]
    pub const fn get_signing_enabled(&self) -> Option<bool> {
        self.signing_enabled
    }

    /// `getSigningHostedZone()`.
    #[must_use]
    pub fn get_signing_hosted_zone(&self) -> Option<&str> {
        self.signing_hosted_zone.as_deref()
    }

    /// `getStatus()`.
    #[must_use]
    pub fn get_status(&self) -> Option<&str> {
        self.status.as_deref()
    }

    /// `getTokens()`.
    #[must_use]
    pub fn get_tokens(&self) -> &[String] {
        self.tokens.as_deref().unwrap_or_default()
    }
}
