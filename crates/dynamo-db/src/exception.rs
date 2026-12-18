//! The `DynamoDB` exception classes the ported operations map: each is a
//! `ClientException` that an operation's exception mapping gives for an
//! AWS error code.
//!
//! `ConditionalCheckFailedException::getItem()` is
//! [`conditional_check_failed_item`].
//!
//! Upstream: async-aws/dynamo-db src/Exception/ConditionalCheckFailedException.php src/Exception/InternalServerErrorException.php src/Exception/ItemCollectionSizeLimitExceededException.php src/Exception/LimitExceededException.php src/Exception/ProvisionedThroughputExceededException.php src/Exception/ReplicatedWriteConflictException.php src/Exception/RequestLimitExceededException.php src/Exception/ResourceInUseException.php src/Exception/ResourceNotFoundException.php src/Exception/ThrottlingException.php src/Exception/TransactionConflictException.php

use async_aws_core::exception::{HttpException, HttpExceptionClass, HttpKind};

use crate::result::attribute_map;
use crate::value_object::AttributeMap;

/// `ConditionalCheckFailedException`.
pub const CONDITIONAL_CHECK_FAILED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\DynamoDb\\Exception\\ConditionalCheckFailedException",
    HttpKind::Client,
);

/// `InternalServerErrorException`.
pub const INTERNAL_SERVER_ERROR: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\DynamoDb\\Exception\\InternalServerErrorException",
    HttpKind::Client,
);

/// `ItemCollectionSizeLimitExceededException`.
pub const ITEM_COLLECTION_SIZE_LIMIT_EXCEEDED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\DynamoDb\\Exception\\ItemCollectionSizeLimitExceededException",
    HttpKind::Client,
);

/// `LimitExceededException`.
pub const LIMIT_EXCEEDED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\DynamoDb\\Exception\\LimitExceededException",
    HttpKind::Client,
);

/// `ProvisionedThroughputExceededException`.
pub const PROVISIONED_THROUGHPUT_EXCEEDED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\DynamoDb\\Exception\\ProvisionedThroughputExceededException",
    HttpKind::Client,
);

/// `ReplicatedWriteConflictException`.
pub const REPLICATED_WRITE_CONFLICT: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\DynamoDb\\Exception\\ReplicatedWriteConflictException",
    HttpKind::Client,
);

/// `RequestLimitExceededException`.
pub const REQUEST_LIMIT_EXCEEDED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\DynamoDb\\Exception\\RequestLimitExceededException",
    HttpKind::Client,
);

/// `ResourceInUseException`.
pub const RESOURCE_IN_USE: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\DynamoDb\\Exception\\ResourceInUseException",
    HttpKind::Client,
);

/// `ResourceNotFoundException`.
pub const RESOURCE_NOT_FOUND: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\DynamoDb\\Exception\\ResourceNotFoundException",
    HttpKind::Client,
);

/// `ThrottlingException`.
pub const THROTTLING: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\DynamoDb\\Exception\\ThrottlingException",
    HttpKind::Client,
);

/// `TransactionConflictException`.
pub const TRANSACTION_CONFLICT: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\DynamoDb\\Exception\\TransactionConflictException",
    HttpKind::Client,
);

/// `ConditionalCheckFailedException::getItem()`: the item of the
/// response body (`toArray(false)`), when `ReturnValuesOnConditionCheckFailure`
/// asked for it.
#[must_use]
pub fn conditional_check_failed_item(exception: &HttpException) -> AttributeMap {
    let data = exception.get_response().to_array(false).unwrap_or_default();
    attribute_map(&data, "Item")
}
