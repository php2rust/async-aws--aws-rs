//! The SES exception classes: each is a `ClientException` (or
//! `ServerException`) that an operation's exception mapping gives for an AWS
//! error code.
//!
//! Upstream: async-aws/ses src/Exception/AccountSuspendedException.php src/Exception/AlreadyExistsException.php src/Exception/BadRequestException.php src/Exception/ConcurrentModificationException.php src/Exception/LimitExceededException.php src/Exception/MailFromDomainNotVerifiedException.php src/Exception/MessageRejectedException.php src/Exception/NotFoundException.php src/Exception/SendingPausedException.php src/Exception/TooManyRequestsException.php

use php2rs_async_aws_core::exception::{HttpExceptionClass, HttpKind};

/// `AccountSuspendedException`.
pub const ACCOUNT_SUSPENDED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Ses\\Exception\\AccountSuspendedException",
    HttpKind::Client,
);

/// `AlreadyExistsException`.
pub const ALREADY_EXISTS: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Ses\\Exception\\AlreadyExistsException",
    HttpKind::Client,
);

/// `BadRequestException`.
pub const BAD_REQUEST: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Ses\\Exception\\BadRequestException",
    HttpKind::Client,
);

/// `ConcurrentModificationException`.
pub const CONCURRENT_MODIFICATION: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Ses\\Exception\\ConcurrentModificationException",
    HttpKind::Server,
);

/// `LimitExceededException`.
pub const LIMIT_EXCEEDED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Ses\\Exception\\LimitExceededException",
    HttpKind::Client,
);

/// `MailFromDomainNotVerifiedException`.
pub const MAIL_FROM_DOMAIN_NOT_VERIFIED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Ses\\Exception\\MailFromDomainNotVerifiedException",
    HttpKind::Client,
);

/// `MessageRejectedException`.
pub const MESSAGE_REJECTED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Ses\\Exception\\MessageRejectedException",
    HttpKind::Client,
);

/// `NotFoundException`.
pub const NOT_FOUND: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Ses\\Exception\\NotFoundException",
    HttpKind::Client,
);

/// `SendingPausedException`.
pub const SENDING_PAUSED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Ses\\Exception\\SendingPausedException",
    HttpKind::Client,
);

/// `TooManyRequestsException`.
pub const TOO_MANY_REQUESTS: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Ses\\Exception\\TooManyRequestsException",
    HttpKind::Client,
);
