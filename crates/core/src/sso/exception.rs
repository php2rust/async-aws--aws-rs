//! The exception classes of the access portal.
//!
//! Upstream: async-aws/sso src/Exception/InvalidRequestException.php src/Exception/ResourceNotFoundException.php src/Exception/TooManyRequestsException.php src/Exception/UnauthorizedException.php

use crate::exception::{HttpExceptionClass, HttpKind};

/// `InvalidRequestException`.
pub const INVALID_REQUEST: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sso\\Exception\\InvalidRequestException",
    HttpKind::Client,
);

/// `ResourceNotFoundException`.
pub const RESOURCE_NOT_FOUND: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sso\\Exception\\ResourceNotFoundException",
    HttpKind::Client,
);

/// `TooManyRequestsException`.
pub const TOO_MANY_REQUESTS: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sso\\Exception\\TooManyRequestsException",
    HttpKind::Client,
);

/// `UnauthorizedException`.
pub const UNAUTHORIZED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Sso\\Exception\\UnauthorizedException",
    HttpKind::Client,
);
