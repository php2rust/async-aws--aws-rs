//! The enums of the OIDC service.
//!
//! Upstream: async-aws/sso-oidc src/Enum/AccessDeniedExceptionReason.php src/Enum/InvalidRequestExceptionReason.php

/// `AccessDeniedExceptionReason`.
pub mod access_denied_exception_reason {
    /// `KMS_ACCESS_DENIED_EXCEPTION`.
    pub const KMS_ACCESS_DENIED_EXCEPTION: &str = "KMS_AccessDeniedException";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        value == KMS_ACCESS_DENIED_EXCEPTION
    }
}

/// `InvalidRequestExceptionReason`.
pub mod invalid_request_exception_reason {
    /// `KMS_DISABLED_EXCEPTION`.
    pub const KMS_DISABLED_EXCEPTION: &str = "KMS_DisabledException";
    /// `KMS_INVALID_KEY_USAGE_EXCEPTION`.
    pub const KMS_INVALID_KEY_USAGE_EXCEPTION: &str = "KMS_InvalidKeyUsageException";
    /// `KMS_INVALID_STATE_EXCEPTION`.
    pub const KMS_INVALID_STATE_EXCEPTION: &str = "KMS_InvalidStateException";
    /// `KMS_NOT_FOUND_EXCEPTION`.
    pub const KMS_NOT_FOUND_EXCEPTION: &str = "KMS_NotFoundException";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [
            KMS_DISABLED_EXCEPTION,
            KMS_INVALID_KEY_USAGE_EXCEPTION,
            KMS_INVALID_STATE_EXCEPTION,
            KMS_NOT_FOUND_EXCEPTION,
        ]
        .contains(&value)
    }
}
