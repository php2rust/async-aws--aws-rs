//! The SQS exception classes: each is a `ClientException` that an
//! operation's exception mapping gives for an AWS error code.
//!
//! Upstream: async-aws/sqs src/Exception/InvalidAddressException.php src/Exception/InvalidAttributeNameException.php src/Exception/InvalidAttributeValueException.php src/Exception/InvalidIdFormatException.php src/Exception/InvalidMessageContentsException.php src/Exception/InvalidSecurityException.php src/Exception/KmsAccessDeniedException.php src/Exception/KmsDisabledException.php src/Exception/KmsInvalidKeyUsageException.php src/Exception/KmsInvalidStateException.php src/Exception/KmsNotFoundException.php src/Exception/KmsOptInRequiredException.php src/Exception/KmsThrottledException.php src/Exception/MessageNotInflightException.php src/Exception/OverLimitException.php src/Exception/PurgeQueueInProgressException.php src/Exception/QueueDeletedRecentlyException.php src/Exception/QueueDoesNotExistException.php src/Exception/QueueNameExistsException.php src/Exception/ReceiptHandleIsInvalidException.php src/Exception/RequestThrottledException.php src/Exception/UnsupportedOperationException.php src/Exception/BatchEntryIdsNotDistinctException.php src/Exception/BatchRequestTooLongException.php src/Exception/EmptyBatchRequestException.php src/Exception/InvalidBatchEntryIdException.php src/Exception/ResourceNotFoundException.php src/Exception/TooManyEntriesInBatchRequestException.php

use php2rs_async_aws_core::exception::{HttpExceptionClass, HttpKind};

/// `InvalidAddressException`.
pub const INVALID_ADDRESS: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sqs\\Exception\\InvalidAddressException",
    HttpKind::Client,
);

/// `InvalidAttributeNameException`.
pub const INVALID_ATTRIBUTE_NAME: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sqs\\Exception\\InvalidAttributeNameException",
    HttpKind::Client,
);

/// `InvalidAttributeValueException`.
pub const INVALID_ATTRIBUTE_VALUE: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sqs\\Exception\\InvalidAttributeValueException",
    HttpKind::Client,
);

/// `InvalidIdFormatException`.
pub const INVALID_ID_FORMAT: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sqs\\Exception\\InvalidIdFormatException",
    HttpKind::Client,
);

/// `InvalidMessageContentsException`.
pub const INVALID_MESSAGE_CONTENTS: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sqs\\Exception\\InvalidMessageContentsException",
    HttpKind::Client,
);

/// `InvalidSecurityException`.
pub const INVALID_SECURITY: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sqs\\Exception\\InvalidSecurityException",
    HttpKind::Client,
);

/// `KmsAccessDeniedException`.
pub const KMS_ACCESS_DENIED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sqs\\Exception\\KmsAccessDeniedException",
    HttpKind::Client,
);

/// `KmsDisabledException`.
pub const KMS_DISABLED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sqs\\Exception\\KmsDisabledException",
    HttpKind::Client,
);

/// `KmsInvalidKeyUsageException`.
pub const KMS_INVALID_KEY_USAGE: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sqs\\Exception\\KmsInvalidKeyUsageException",
    HttpKind::Client,
);

/// `KmsInvalidStateException`.
pub const KMS_INVALID_STATE: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sqs\\Exception\\KmsInvalidStateException",
    HttpKind::Client,
);

/// `KmsNotFoundException`.
pub const KMS_NOT_FOUND: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sqs\\Exception\\KmsNotFoundException",
    HttpKind::Client,
);

/// `KmsOptInRequiredException`.
pub const KMS_OPT_IN_REQUIRED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sqs\\Exception\\KmsOptInRequiredException",
    HttpKind::Client,
);

/// `KmsThrottledException`.
pub const KMS_THROTTLED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sqs\\Exception\\KmsThrottledException",
    HttpKind::Client,
);

/// `MessageNotInflightException`.
pub const MESSAGE_NOT_INFLIGHT: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sqs\\Exception\\MessageNotInflightException",
    HttpKind::Client,
);

/// `OverLimitException`.
pub const OVER_LIMIT: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sqs\\Exception\\OverLimitException",
    HttpKind::Client,
);

/// `PurgeQueueInProgressException`.
pub const PURGE_QUEUE_IN_PROGRESS: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sqs\\Exception\\PurgeQueueInProgressException",
    HttpKind::Client,
);

/// `QueueDeletedRecentlyException`.
pub const QUEUE_DELETED_RECENTLY: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sqs\\Exception\\QueueDeletedRecentlyException",
    HttpKind::Client,
);

/// `QueueDoesNotExistException`.
pub const QUEUE_DOES_NOT_EXIST: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sqs\\Exception\\QueueDoesNotExistException",
    HttpKind::Client,
);

/// `QueueNameExistsException`.
pub const QUEUE_NAME_EXISTS: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sqs\\Exception\\QueueNameExistsException",
    HttpKind::Client,
);

/// `ReceiptHandleIsInvalidException`.
pub const RECEIPT_HANDLE_IS_INVALID: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sqs\\Exception\\ReceiptHandleIsInvalidException",
    HttpKind::Client,
);

/// `RequestThrottledException`.
pub const REQUEST_THROTTLED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sqs\\Exception\\RequestThrottledException",
    HttpKind::Client,
);

/// `UnsupportedOperationException`.
pub const UNSUPPORTED_OPERATION: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sqs\\Exception\\UnsupportedOperationException",
    HttpKind::Client,
);

/// `BatchEntryIdsNotDistinctException`.
pub const BATCH_ENTRY_IDS_NOT_DISTINCT: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sqs\\Exception\\BatchEntryIdsNotDistinctException",
    HttpKind::Client,
);

/// `BatchRequestTooLongException`.
pub const BATCH_REQUEST_TOO_LONG: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sqs\\Exception\\BatchRequestTooLongException",
    HttpKind::Client,
);

/// `EmptyBatchRequestException`.
pub const EMPTY_BATCH_REQUEST: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sqs\\Exception\\EmptyBatchRequestException",
    HttpKind::Client,
);

/// `InvalidBatchEntryIdException`.
pub const INVALID_BATCH_ENTRY_ID: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sqs\\Exception\\InvalidBatchEntryIdException",
    HttpKind::Client,
);

/// `ResourceNotFoundException`.
pub const RESOURCE_NOT_FOUND: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sqs\\Exception\\ResourceNotFoundException",
    HttpKind::Client,
);

/// `TooManyEntriesInBatchRequestException`.
pub const TOO_MANY_ENTRIES_IN_BATCH_REQUEST: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sqs\\Exception\\TooManyEntriesInBatchRequestException",
    HttpKind::Client,
);
