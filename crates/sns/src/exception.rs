//! The SNS exception classes `Publish` maps: each is a `ClientException`
//! (or `ServerException`) that the exception mapping gives for an AWS error
//! code.
//!
//! Upstream: async-aws/sns src/Exception/AuthorizationErrorException.php src/Exception/EndpointDisabledException.php src/Exception/InternalErrorException.php src/Exception/InvalidParameterException.php src/Exception/InvalidParameterValueException.php src/Exception/InvalidSecurityException.php src/Exception/KMSAccessDeniedException.php src/Exception/KMSDisabledException.php src/Exception/KMSInvalidStateException.php src/Exception/KMSNotFoundException.php src/Exception/KMSOptInRequiredException.php src/Exception/KMSThrottlingException.php src/Exception/NotFoundException.php src/Exception/PlatformApplicationDisabledException.php src/Exception/ValidationException.php src/Exception/BatchEntryIdsNotDistinctException.php src/Exception/BatchRequestTooLongException.php src/Exception/ConcurrentAccessException.php src/Exception/EmptyBatchRequestException.php src/Exception/FilterPolicyLimitExceededException.php src/Exception/InvalidBatchEntryIdException.php src/Exception/InvalidStateException.php src/Exception/ReplayLimitExceededException.php src/Exception/StaleTagException.php src/Exception/SubscriptionLimitExceededException.php src/Exception/TagLimitExceededException.php src/Exception/TagPolicyException.php src/Exception/TooManyEntriesInBatchRequestException.php src/Exception/TopicLimitExceededException.php

use php2rs_async_aws_core::exception::{HttpExceptionClass, HttpKind};

/// `AuthorizationErrorException`.
pub const AUTHORIZATION_ERROR: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\AuthorizationErrorException",
    HttpKind::Client,
);

/// `EndpointDisabledException`.
pub const ENDPOINT_DISABLED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\EndpointDisabledException",
    HttpKind::Client,
);

/// `InternalErrorException`.
pub const INTERNAL_ERROR: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\InternalErrorException",
    HttpKind::Server,
);

/// `InvalidParameterException`.
pub const INVALID_PARAMETER: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\InvalidParameterException",
    HttpKind::Client,
);

/// `InvalidParameterValueException`.
pub const INVALID_PARAMETER_VALUE: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\InvalidParameterValueException",
    HttpKind::Client,
);

/// `InvalidSecurityException`.
pub const INVALID_SECURITY: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\InvalidSecurityException",
    HttpKind::Client,
);

/// `KMSAccessDeniedException`.
pub const KMS_ACCESS_DENIED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\KMSAccessDeniedException",
    HttpKind::Client,
);

/// `KMSDisabledException`.
pub const KMS_DISABLED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\KMSDisabledException",
    HttpKind::Client,
);

/// `KMSInvalidStateException`.
pub const KMS_INVALID_STATE: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\KMSInvalidStateException",
    HttpKind::Client,
);

/// `KMSNotFoundException`.
pub const KMS_NOT_FOUND: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\KMSNotFoundException",
    HttpKind::Client,
);

/// `KMSOptInRequiredException`.
pub const KMS_OPT_IN_REQUIRED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\KMSOptInRequiredException",
    HttpKind::Client,
);

/// `KMSThrottlingException`.
pub const KMS_THROTTLING: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\KMSThrottlingException",
    HttpKind::Client,
);

/// `NotFoundException`.
pub const NOT_FOUND: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\NotFoundException",
    HttpKind::Client,
);

/// `PlatformApplicationDisabledException`.
pub const PLATFORM_APPLICATION_DISABLED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\PlatformApplicationDisabledException",
    HttpKind::Client,
);

/// `ValidationException`.
pub const VALIDATION: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\ValidationException",
    HttpKind::Client,
);

/// `BatchEntryIdsNotDistinctException`.
pub const BATCH_ENTRY_IDS_NOT_DISTINCT: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\BatchEntryIdsNotDistinctException",
    HttpKind::Client,
);

/// `BatchRequestTooLongException`.
pub const BATCH_REQUEST_TOO_LONG: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\BatchRequestTooLongException",
    HttpKind::Client,
);

/// `ConcurrentAccessException`.
pub const CONCURRENT_ACCESS: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\ConcurrentAccessException",
    HttpKind::Client,
);

/// `EmptyBatchRequestException`.
pub const EMPTY_BATCH_REQUEST: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\EmptyBatchRequestException",
    HttpKind::Client,
);

/// `FilterPolicyLimitExceededException`.
pub const FILTER_POLICY_LIMIT_EXCEEDED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\FilterPolicyLimitExceededException",
    HttpKind::Client,
);

/// `InvalidBatchEntryIdException`.
pub const INVALID_BATCH_ENTRY_ID: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\InvalidBatchEntryIdException",
    HttpKind::Client,
);

/// `InvalidStateException`.
pub const INVALID_STATE: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\InvalidStateException",
    HttpKind::Client,
);

/// `ReplayLimitExceededException`.
pub const REPLAY_LIMIT_EXCEEDED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\ReplayLimitExceededException",
    HttpKind::Client,
);

/// `StaleTagException`.
pub const STALE_TAG: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\StaleTagException",
    HttpKind::Client,
);

/// `SubscriptionLimitExceededException`.
pub const SUBSCRIPTION_LIMIT_EXCEEDED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\SubscriptionLimitExceededException",
    HttpKind::Client,
);

/// `TagLimitExceededException`.
pub const TAG_LIMIT_EXCEEDED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\TagLimitExceededException",
    HttpKind::Client,
);

/// `TagPolicyException`.
pub const TAG_POLICY: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\TagPolicyException",
    HttpKind::Client,
);

/// `TooManyEntriesInBatchRequestException`.
pub const TOO_MANY_ENTRIES_IN_BATCH_REQUEST: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\TooManyEntriesInBatchRequestException",
    HttpKind::Client,
);

/// `TopicLimitExceededException`.
pub const TOPIC_LIMIT_EXCEEDED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sns\\Exception\\TopicLimitExceededException",
    HttpKind::Client,
);
