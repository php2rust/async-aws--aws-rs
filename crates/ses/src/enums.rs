//! The SES enums: the names an input accepts, and `UNKNOWN_TO_SDK` for a
//! name a result does not know. Upstream's `Enum\` namespace (`enum` is a
//! Rust keyword).
//!
//! Upstream: async-aws/ses src/Enum/AttachmentContentDisposition.php src/Enum/AttachmentContentTransferEncoding.php src/Enum/BehaviorOnMxFailure.php src/Enum/DkimSigningAttributesOrigin.php src/Enum/DkimSigningKeyLength.php src/Enum/DkimStatus.php src/Enum/FeatureStatus.php src/Enum/IdentityType.php src/Enum/MailFromDomainStatus.php src/Enum/SuppressionListReason.php src/Enum/VerificationError.php src/Enum/VerificationStatus.php

/// `AttachmentContentDisposition`.
pub mod attachment_content_disposition {
    /// `ATTACHMENT`.
    pub const ATTACHMENT: &str = "ATTACHMENT";
    /// `INLINE`.
    pub const INLINE: &str = "INLINE";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [ATTACHMENT, INLINE].contains(&value)
    }
}

/// `AttachmentContentTransferEncoding`.
pub mod attachment_content_transfer_encoding {
    /// `BASE64`.
    pub const BASE64: &str = "BASE64";
    /// `QUOTED_PRINTABLE`.
    pub const QUOTED_PRINTABLE: &str = "QUOTED_PRINTABLE";
    /// `SEVEN_BIT`.
    pub const SEVEN_BIT: &str = "SEVEN_BIT";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [BASE64, QUOTED_PRINTABLE, SEVEN_BIT].contains(&value)
    }
}

/// `BehaviorOnMxFailure`.
pub mod behavior_on_mx_failure {
    /// `REJECT_MESSAGE`.
    pub const REJECT_MESSAGE: &str = "REJECT_MESSAGE";
    /// `USE_DEFAULT_VALUE`.
    pub const USE_DEFAULT_VALUE: &str = "USE_DEFAULT_VALUE";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [REJECT_MESSAGE, USE_DEFAULT_VALUE].contains(&value)
    }
}

/// `DkimSigningAttributesOrigin`.
pub mod dkim_signing_attributes_origin {
    /// `AWS_SES`.
    pub const AWS_SES: &str = "AWS_SES";
    /// `AWS_SES_AF_SOUTH_1`.
    pub const AWS_SES_AF_SOUTH_1: &str = "AWS_SES_AF_SOUTH_1";
    /// `AWS_SES_AP_NORTHEAST_1`.
    pub const AWS_SES_AP_NORTHEAST_1: &str = "AWS_SES_AP_NORTHEAST_1";
    /// `AWS_SES_AP_NORTHEAST_2`.
    pub const AWS_SES_AP_NORTHEAST_2: &str = "AWS_SES_AP_NORTHEAST_2";
    /// `AWS_SES_AP_NORTHEAST_3`.
    pub const AWS_SES_AP_NORTHEAST_3: &str = "AWS_SES_AP_NORTHEAST_3";
    /// `AWS_SES_AP_SOUTHEAST_1`.
    pub const AWS_SES_AP_SOUTHEAST_1: &str = "AWS_SES_AP_SOUTHEAST_1";
    /// `AWS_SES_AP_SOUTHEAST_2`.
    pub const AWS_SES_AP_SOUTHEAST_2: &str = "AWS_SES_AP_SOUTHEAST_2";
    /// `AWS_SES_AP_SOUTHEAST_3`.
    pub const AWS_SES_AP_SOUTHEAST_3: &str = "AWS_SES_AP_SOUTHEAST_3";
    /// `AWS_SES_AP_SOUTHEAST_5`.
    pub const AWS_SES_AP_SOUTHEAST_5: &str = "AWS_SES_AP_SOUTHEAST_5";
    /// `AWS_SES_AP_SOUTH_1`.
    pub const AWS_SES_AP_SOUTH_1: &str = "AWS_SES_AP_SOUTH_1";
    /// `AWS_SES_AP_SOUTH_2`.
    pub const AWS_SES_AP_SOUTH_2: &str = "AWS_SES_AP_SOUTH_2";
    /// `AWS_SES_CA_CENTRAL_1`.
    pub const AWS_SES_CA_CENTRAL_1: &str = "AWS_SES_CA_CENTRAL_1";
    /// `AWS_SES_CA_WEST_1`.
    pub const AWS_SES_CA_WEST_1: &str = "AWS_SES_CA_WEST_1";
    /// `AWS_SES_EU_CENTRAL_1`.
    pub const AWS_SES_EU_CENTRAL_1: &str = "AWS_SES_EU_CENTRAL_1";
    /// `AWS_SES_EU_CENTRAL_2`.
    pub const AWS_SES_EU_CENTRAL_2: &str = "AWS_SES_EU_CENTRAL_2";
    /// `AWS_SES_EU_NORTH_1`.
    pub const AWS_SES_EU_NORTH_1: &str = "AWS_SES_EU_NORTH_1";
    /// `AWS_SES_EU_SOUTH_1`.
    pub const AWS_SES_EU_SOUTH_1: &str = "AWS_SES_EU_SOUTH_1";
    /// `AWS_SES_EU_WEST_1`.
    pub const AWS_SES_EU_WEST_1: &str = "AWS_SES_EU_WEST_1";
    /// `AWS_SES_EU_WEST_2`.
    pub const AWS_SES_EU_WEST_2: &str = "AWS_SES_EU_WEST_2";
    /// `AWS_SES_EU_WEST_3`.
    pub const AWS_SES_EU_WEST_3: &str = "AWS_SES_EU_WEST_3";
    /// `AWS_SES_IL_CENTRAL_1`.
    pub const AWS_SES_IL_CENTRAL_1: &str = "AWS_SES_IL_CENTRAL_1";
    /// `AWS_SES_ME_CENTRAL_1`.
    pub const AWS_SES_ME_CENTRAL_1: &str = "AWS_SES_ME_CENTRAL_1";
    /// `AWS_SES_ME_SOUTH_1`.
    pub const AWS_SES_ME_SOUTH_1: &str = "AWS_SES_ME_SOUTH_1";
    /// `AWS_SES_SA_EAST_1`.
    pub const AWS_SES_SA_EAST_1: &str = "AWS_SES_SA_EAST_1";
    /// `AWS_SES_US_EAST_1`.
    pub const AWS_SES_US_EAST_1: &str = "AWS_SES_US_EAST_1";
    /// `AWS_SES_US_EAST_2`.
    pub const AWS_SES_US_EAST_2: &str = "AWS_SES_US_EAST_2";
    /// `AWS_SES_US_GOV_EAST_1`.
    pub const AWS_SES_US_GOV_EAST_1: &str = "AWS_SES_US_GOV_EAST_1";
    /// `AWS_SES_US_GOV_WEST_1`.
    pub const AWS_SES_US_GOV_WEST_1: &str = "AWS_SES_US_GOV_WEST_1";
    /// `AWS_SES_US_WEST_1`.
    pub const AWS_SES_US_WEST_1: &str = "AWS_SES_US_WEST_1";
    /// `AWS_SES_US_WEST_2`.
    pub const AWS_SES_US_WEST_2: &str = "AWS_SES_US_WEST_2";
    /// `EXTERNAL`.
    pub const EXTERNAL: &str = "EXTERNAL";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [
            AWS_SES,
            AWS_SES_AF_SOUTH_1,
            AWS_SES_AP_NORTHEAST_1,
            AWS_SES_AP_NORTHEAST_2,
            AWS_SES_AP_NORTHEAST_3,
            AWS_SES_AP_SOUTHEAST_1,
            AWS_SES_AP_SOUTHEAST_2,
            AWS_SES_AP_SOUTHEAST_3,
            AWS_SES_AP_SOUTHEAST_5,
            AWS_SES_AP_SOUTH_1,
            AWS_SES_AP_SOUTH_2,
            AWS_SES_CA_CENTRAL_1,
            AWS_SES_CA_WEST_1,
            AWS_SES_EU_CENTRAL_1,
            AWS_SES_EU_CENTRAL_2,
            AWS_SES_EU_NORTH_1,
            AWS_SES_EU_SOUTH_1,
            AWS_SES_EU_WEST_1,
            AWS_SES_EU_WEST_2,
            AWS_SES_EU_WEST_3,
            AWS_SES_IL_CENTRAL_1,
            AWS_SES_ME_CENTRAL_1,
            AWS_SES_ME_SOUTH_1,
            AWS_SES_SA_EAST_1,
            AWS_SES_US_EAST_1,
            AWS_SES_US_EAST_2,
            AWS_SES_US_GOV_EAST_1,
            AWS_SES_US_GOV_WEST_1,
            AWS_SES_US_WEST_1,
            AWS_SES_US_WEST_2,
            EXTERNAL,
        ]
        .contains(&value)
    }
}

/// `DkimSigningKeyLength`.
pub mod dkim_signing_key_length {
    /// `RSA_1024_BIT`.
    pub const RSA_1024_BIT: &str = "RSA_1024_BIT";
    /// `RSA_2048_BIT`.
    pub const RSA_2048_BIT: &str = "RSA_2048_BIT";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [RSA_1024_BIT, RSA_2048_BIT].contains(&value)
    }
}

/// `DkimStatus`.
pub mod dkim_status {
    /// `FAILED`.
    pub const FAILED: &str = "FAILED";
    /// `NOT_STARTED`.
    pub const NOT_STARTED: &str = "NOT_STARTED";
    /// `PENDING`.
    pub const PENDING: &str = "PENDING";
    /// `SUCCESS`.
    pub const SUCCESS: &str = "SUCCESS";
    /// `TEMPORARY_FAILURE`.
    pub const TEMPORARY_FAILURE: &str = "TEMPORARY_FAILURE";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [FAILED, NOT_STARTED, PENDING, SUCCESS, TEMPORARY_FAILURE].contains(&value)
    }
}

/// `FeatureStatus`.
pub mod feature_status {
    /// `DISABLED`.
    pub const DISABLED: &str = "DISABLED";
    /// `ENABLED`.
    pub const ENABLED: &str = "ENABLED";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [DISABLED, ENABLED].contains(&value)
    }
}

/// `IdentityType`.
pub mod identity_type {
    /// `DOMAIN`.
    pub const DOMAIN: &str = "DOMAIN";
    /// `EMAIL_ADDRESS`.
    pub const EMAIL_ADDRESS: &str = "EMAIL_ADDRESS";
    /// `MANAGED_DOMAIN`.
    pub const MANAGED_DOMAIN: &str = "MANAGED_DOMAIN";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [DOMAIN, EMAIL_ADDRESS, MANAGED_DOMAIN].contains(&value)
    }
}

/// `MailFromDomainStatus`.
pub mod mail_from_domain_status {
    /// `FAILED`.
    pub const FAILED: &str = "FAILED";
    /// `PENDING`.
    pub const PENDING: &str = "PENDING";
    /// `SUCCESS`.
    pub const SUCCESS: &str = "SUCCESS";
    /// `TEMPORARY_FAILURE`.
    pub const TEMPORARY_FAILURE: &str = "TEMPORARY_FAILURE";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [FAILED, PENDING, SUCCESS, TEMPORARY_FAILURE].contains(&value)
    }
}

/// `SuppressionListReason`.
pub mod suppression_list_reason {
    /// `BOUNCE`.
    pub const BOUNCE: &str = "BOUNCE";
    /// `COMPLAINT`.
    pub const COMPLAINT: &str = "COMPLAINT";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [BOUNCE, COMPLAINT].contains(&value)
    }
}

/// `VerificationError`.
pub mod verification_error {
    /// `DNS_SERVER_ERROR`.
    pub const DNS_SERVER_ERROR: &str = "DNS_SERVER_ERROR";
    /// `HOST_NOT_FOUND`.
    pub const HOST_NOT_FOUND: &str = "HOST_NOT_FOUND";
    /// `INVALID_VALUE`.
    pub const INVALID_VALUE: &str = "INVALID_VALUE";
    /// `REPLICATION_ACCESS_DENIED`.
    pub const REPLICATION_ACCESS_DENIED: &str = "REPLICATION_ACCESS_DENIED";
    /// `REPLICATION_PRIMARY_BYO_DKIM_NOT_SUPPORTED`.
    pub const REPLICATION_PRIMARY_BYO_DKIM_NOT_SUPPORTED: &str =
        "REPLICATION_PRIMARY_BYO_DKIM_NOT_SUPPORTED";
    /// `REPLICATION_PRIMARY_INVALID_REGION`.
    pub const REPLICATION_PRIMARY_INVALID_REGION: &str = "REPLICATION_PRIMARY_INVALID_REGION";
    /// `REPLICATION_PRIMARY_NOT_FOUND`.
    pub const REPLICATION_PRIMARY_NOT_FOUND: &str = "REPLICATION_PRIMARY_NOT_FOUND";
    /// `REPLICATION_REPLICA_AS_PRIMARY_NOT_SUPPORTED`.
    pub const REPLICATION_REPLICA_AS_PRIMARY_NOT_SUPPORTED: &str =
        "REPLICATION_REPLICA_AS_PRIMARY_NOT_SUPPORTED";
    /// `SERVICE_ERROR`.
    pub const SERVICE_ERROR: &str = "SERVICE_ERROR";
    /// `TYPE_NOT_FOUND`.
    pub const TYPE_NOT_FOUND: &str = "TYPE_NOT_FOUND";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [
            DNS_SERVER_ERROR,
            HOST_NOT_FOUND,
            INVALID_VALUE,
            REPLICATION_ACCESS_DENIED,
            REPLICATION_PRIMARY_BYO_DKIM_NOT_SUPPORTED,
            REPLICATION_PRIMARY_INVALID_REGION,
            REPLICATION_PRIMARY_NOT_FOUND,
            REPLICATION_REPLICA_AS_PRIMARY_NOT_SUPPORTED,
            SERVICE_ERROR,
            TYPE_NOT_FOUND,
        ]
        .contains(&value)
    }
}

/// `VerificationStatus`.
pub mod verification_status {
    /// `FAILED`.
    pub const FAILED: &str = "FAILED";
    /// `NOT_STARTED`.
    pub const NOT_STARTED: &str = "NOT_STARTED";
    /// `PENDING`.
    pub const PENDING: &str = "PENDING";
    /// `SUCCESS`.
    pub const SUCCESS: &str = "SUCCESS";
    /// `TEMPORARY_FAILURE`.
    pub const TEMPORARY_FAILURE: &str = "TEMPORARY_FAILURE";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [FAILED, NOT_STARTED, PENDING, SUCCESS, TEMPORARY_FAILURE].contains(&value)
    }
}
