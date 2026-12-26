//! `MailFromAttributes`.
//!
//! Upstream: async-aws/ses src/ValueObject/MailFromAttributes.php

/// `MailFromAttributes`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MailFromAttributes {
    /// `MailFromDomain`.
    pub mail_from_domain: String,
    /// `MailFromDomainStatus`.
    pub mail_from_domain_status: String,
    /// `BehaviorOnMxFailure`.
    pub behavior_on_mx_failure: String,
}

impl MailFromAttributes {
    /// `getBehaviorOnMxFailure()`.
    #[must_use]
    pub fn get_behavior_on_mx_failure(&self) -> &str {
        &self.behavior_on_mx_failure
    }

    /// `getMailFromDomain()`.
    #[must_use]
    pub fn get_mail_from_domain(&self) -> &str {
        &self.mail_from_domain
    }

    /// `getMailFromDomainStatus()`.
    #[must_use]
    pub fn get_mail_from_domain_status(&self) -> &str {
        &self.mail_from_domain_status
    }
}
