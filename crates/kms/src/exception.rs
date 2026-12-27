//! The KMS exception classes: each is a `ClientException` that an
//! operation's exception mapping gives for an AWS error code.
//!
//! Upstream: async-aws/kms src/Exception/AlreadyExistsException.php src/Exception/CloudHsmClusterInvalidConfigurationException.php src/Exception/CustomKeyStoreInvalidStateException.php src/Exception/CustomKeyStoreNotFoundException.php src/Exception/DependencyTimeoutException.php src/Exception/DisabledException.php src/Exception/DryRunOperationException.php src/Exception/IncorrectKeyException.php src/Exception/InvalidAliasNameException.php src/Exception/InvalidArnException.php src/Exception/InvalidCiphertextException.php src/Exception/InvalidGrantTokenException.php src/Exception/InvalidKeyUsageException.php src/Exception/InvalidMarkerException.php src/Exception/KMSInternalException.php src/Exception/KMSInvalidSignatureException.php src/Exception/KMSInvalidStateException.php src/Exception/KeyUnavailableException.php src/Exception/LimitExceededException.php src/Exception/MalformedPolicyDocumentException.php src/Exception/NotFoundException.php src/Exception/TagException.php src/Exception/UnsupportedOperationException.php src/Exception/XksKeyAlreadyInUseException.php src/Exception/XksKeyInvalidConfigurationException.php src/Exception/XksKeyNotFoundException.php

use php2rs_async_aws_core::exception::{HttpExceptionClass, HttpKind};

/// `AlreadyExistsException`.
pub const ALREADY_EXISTS: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Kms\\Exception\\AlreadyExistsException",
    HttpKind::Client,
);

/// `CloudHsmClusterInvalidConfigurationException`.
pub const CLOUD_HSM_CLUSTER_INVALID_CONFIGURATION: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Kms\\Exception\\CloudHsmClusterInvalidConfigurationException",
    HttpKind::Client,
);

/// `CustomKeyStoreInvalidStateException`.
pub const CUSTOM_KEY_STORE_INVALID_STATE: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Kms\\Exception\\CustomKeyStoreInvalidStateException",
    HttpKind::Client,
);

/// `CustomKeyStoreNotFoundException`.
pub const CUSTOM_KEY_STORE_NOT_FOUND: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Kms\\Exception\\CustomKeyStoreNotFoundException",
    HttpKind::Client,
);

/// `DependencyTimeoutException`.
pub const DEPENDENCY_TIMEOUT: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Kms\\Exception\\DependencyTimeoutException",
    HttpKind::Client,
);

/// `DisabledException`.
pub const DISABLED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Kms\\Exception\\DisabledException",
    HttpKind::Client,
);

/// `DryRunOperationException`.
pub const DRY_RUN_OPERATION: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Kms\\Exception\\DryRunOperationException",
    HttpKind::Client,
);

/// `IncorrectKeyException`.
pub const INCORRECT_KEY: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Kms\\Exception\\IncorrectKeyException",
    HttpKind::Client,
);

/// `InvalidAliasNameException`.
pub const INVALID_ALIAS_NAME: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Kms\\Exception\\InvalidAliasNameException",
    HttpKind::Client,
);

/// `InvalidArnException`.
pub const INVALID_ARN: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Kms\\Exception\\InvalidArnException",
    HttpKind::Client,
);

/// `InvalidCiphertextException`.
pub const INVALID_CIPHERTEXT: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Kms\\Exception\\InvalidCiphertextException",
    HttpKind::Client,
);

/// `InvalidGrantTokenException`.
pub const INVALID_GRANT_TOKEN: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Kms\\Exception\\InvalidGrantTokenException",
    HttpKind::Client,
);

/// `InvalidKeyUsageException`.
pub const INVALID_KEY_USAGE: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Kms\\Exception\\InvalidKeyUsageException",
    HttpKind::Client,
);

/// `InvalidMarkerException`.
pub const INVALID_MARKER: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Kms\\Exception\\InvalidMarkerException",
    HttpKind::Client,
);

/// `KMSInternalException`.
pub const KMS_INTERNAL: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Kms\\Exception\\KMSInternalException",
    HttpKind::Client,
);

/// `KMSInvalidSignatureException`.
pub const KMS_INVALID_SIGNATURE: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Kms\\Exception\\KMSInvalidSignatureException",
    HttpKind::Client,
);

/// `KMSInvalidStateException`.
pub const KMS_INVALID_STATE: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Kms\\Exception\\KMSInvalidStateException",
    HttpKind::Client,
);

/// `KeyUnavailableException`.
pub const KEY_UNAVAILABLE: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Kms\\Exception\\KeyUnavailableException",
    HttpKind::Client,
);

/// `LimitExceededException`.
pub const LIMIT_EXCEEDED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Kms\\Exception\\LimitExceededException",
    HttpKind::Client,
);

/// `MalformedPolicyDocumentException`.
pub const MALFORMED_POLICY_DOCUMENT: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Kms\\Exception\\MalformedPolicyDocumentException",
    HttpKind::Client,
);

/// `NotFoundException`.
pub const NOT_FOUND: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Kms\\Exception\\NotFoundException",
    HttpKind::Client,
);

/// `TagException`.
pub const TAG: HttpExceptionClass =
    HttpExceptionClass::new("AsyncAws\\Kms\\Exception\\TagException", HttpKind::Client);

/// `UnsupportedOperationException`.
pub const UNSUPPORTED_OPERATION: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Kms\\Exception\\UnsupportedOperationException",
    HttpKind::Client,
);

/// `XksKeyAlreadyInUseException`.
pub const XKS_KEY_ALREADY_IN_USE: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Kms\\Exception\\XksKeyAlreadyInUseException",
    HttpKind::Client,
);

/// `XksKeyInvalidConfigurationException`.
pub const XKS_KEY_INVALID_CONFIGURATION: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Kms\\Exception\\XksKeyInvalidConfigurationException",
    HttpKind::Client,
);

/// `XksKeyNotFoundException`.
pub const XKS_KEY_NOT_FOUND: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Kms\\Exception\\XksKeyNotFoundException",
    HttpKind::Client,
);
