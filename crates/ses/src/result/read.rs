//! The value objects of the results, read from a response: what the
//! `populateResult*()` methods that every result class repeats do.
//!
//! Upstream: none

use php2rs_async_aws_core::json;
use php2rs_compatibility_tools::value::PhpArray;

use crate::enums::{
    behavior_on_mx_failure, dkim_signing_attributes_origin, dkim_signing_key_length, dkim_status,
    mail_from_domain_status, suppression_list_reason, verification_error,
};
use crate::value_object::{
    DkimAttributes, MailFromAttributes, SoaRecord, SuppressedDestination,
    SuppressedDestinationAttributes, Tag, VerificationInfo,
};

/// `populateResultDkimAttributes()`.
pub(super) fn dkim_attributes(json: &PhpArray) -> DkimAttributes {
    DkimAttributes {
        signing_enabled: json::boolean(json, "SigningEnabled"),
        status: json::enumeration(json, "Status", dkim_status::exists),
        tokens: json::array(json, "Tokens").map(json::strings),
        signing_hosted_zone: json::string(json, "SigningHostedZone"),
        signing_attributes_origin: json::enumeration(
            json,
            "SigningAttributesOrigin",
            dkim_signing_attributes_origin::exists,
        ),
        next_signing_key_length: json::enumeration(
            json,
            "NextSigningKeyLength",
            dkim_signing_key_length::exists,
        ),
        current_signing_key_length: json::enumeration(
            json,
            "CurrentSigningKeyLength",
            dkim_signing_key_length::exists,
        ),
        last_key_generation_timestamp: json::date(json, "LastKeyGenerationTimestamp"),
    }
}

/// `populateResultMailFromAttributes()`.
pub(super) fn mail_from_attributes(json: &PhpArray) -> MailFromAttributes {
    MailFromAttributes {
        mail_from_domain: json::string(json, "MailFromDomain").unwrap_or_default(),
        mail_from_domain_status: json::required_enumeration(
            json,
            "MailFromDomainStatus",
            mail_from_domain_status::exists,
        ),
        behavior_on_mx_failure: json::required_enumeration(
            json,
            "BehaviorOnMxFailure",
            behavior_on_mx_failure::exists,
        ),
    }
}

/// `populateResultSOARecord()`.
pub(super) fn soa_record(json: &PhpArray) -> SoaRecord {
    SoaRecord {
        primary_name_server: json::string(json, "PrimaryNameServer"),
        admin_email: json::string(json, "AdminEmail"),
        serial_number: json::int(json, "SerialNumber"),
    }
}

/// `populateResultSuppressedDestination()`.
pub(super) fn suppressed_destination(json: &PhpArray) -> SuppressedDestination {
    SuppressedDestination {
        email_address: json::string(json, "EmailAddress").unwrap_or_default(),
        reason: json::required_enumeration(json, "Reason", suppression_list_reason::exists),
        last_update_time: json::required_date(json, "LastUpdateTime"),
        attributes: json::filled(json, "Attributes").map(suppressed_destination_attributes),
        tenant_name: json::string(json, "TenantName"),
    }
}

/// `populateResultSuppressedDestinationAttributes()`.
pub(super) fn suppressed_destination_attributes(
    json: &PhpArray,
) -> SuppressedDestinationAttributes {
    SuppressedDestinationAttributes {
        message_id: json::string(json, "MessageId"),
        feedback_id: json::string(json, "FeedbackId"),
    }
}

/// `populateResultTag()`.
pub(super) fn tag(json: &PhpArray) -> Tag {
    Tag {
        key: json::string(json, "Key").unwrap_or_default(),
        value: json::string(json, "Value").unwrap_or_default(),
    }
}

/// `populateResultVerificationInfo()`.
pub(super) fn verification_info(json: &PhpArray) -> VerificationInfo {
    VerificationInfo {
        last_checked_timestamp: json::date(json, "LastCheckedTimestamp"),
        last_success_timestamp: json::date(json, "LastSuccessTimestamp"),
        error_type: json::enumeration(json, "ErrorType", verification_error::exists),
        soa_record: json::filled(json, "SOARecord").map(soa_record),
    }
}
