//! The exception classes of the OIDC service, and the fields that they
//! read from the response.
//!
//! Upstream: async-aws/sso-oidc src/Exception/AccessDeniedException.php src/Exception/AuthorizationPendingException.php src/Exception/ExpiredTokenException.php src/Exception/InternalServerException.php src/Exception/InvalidClientException.php src/Exception/InvalidClientMetadataException.php src/Exception/InvalidGrantException.php src/Exception/InvalidRedirectUriException.php src/Exception/InvalidRequestException.php src/Exception/InvalidScopeException.php src/Exception/SlowDownException.php src/Exception/UnauthorizedClientException.php src/Exception/UnsupportedGrantTypeException.php

use php2rs_compatibility_tools::value::PhpArray;

use super::enums::{access_denied_exception_reason, invalid_request_exception_reason};
use crate::exception::{HttpException, HttpExceptionClass, HttpKind};
use crate::json;

/// `AccessDeniedException`.
pub const ACCESS_DENIED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\SsoOidc\\Exception\\AccessDeniedException",
    HttpKind::Client,
);

/// `AuthorizationPendingException`.
pub const AUTHORIZATION_PENDING: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\SsoOidc\\Exception\\AuthorizationPendingException",
    HttpKind::Client,
);

/// `ExpiredTokenException`.
pub const EXPIRED_TOKEN: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\SsoOidc\\Exception\\ExpiredTokenException",
    HttpKind::Client,
);

/// `InternalServerException`.
pub const INTERNAL_SERVER: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\SsoOidc\\Exception\\InternalServerException",
    HttpKind::Server,
);

/// `InvalidClientException`.
pub const INVALID_CLIENT: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\SsoOidc\\Exception\\InvalidClientException",
    HttpKind::Client,
);

/// `InvalidClientMetadataException`.
pub const INVALID_CLIENT_METADATA: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\SsoOidc\\Exception\\InvalidClientMetadataException",
    HttpKind::Client,
);

/// `InvalidGrantException`.
pub const INVALID_GRANT: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\SsoOidc\\Exception\\InvalidGrantException",
    HttpKind::Client,
);

/// `InvalidRedirectUriException`.
pub const INVALID_REDIRECT_URI: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\SsoOidc\\Exception\\InvalidRedirectUriException",
    HttpKind::Client,
);

/// `InvalidRequestException`.
pub const INVALID_REQUEST: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\SsoOidc\\Exception\\InvalidRequestException",
    HttpKind::Client,
);

/// `InvalidScopeException`.
pub const INVALID_SCOPE: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\SsoOidc\\Exception\\InvalidScopeException",
    HttpKind::Client,
);

/// `SlowDownException`.
pub const SLOW_DOWN: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\SsoOidc\\Exception\\SlowDownException",
    HttpKind::Client,
);

/// `UnauthorizedClientException`.
pub const UNAUTHORIZED_CLIENT: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\SsoOidc\\Exception\\UnauthorizedClientException",
    HttpKind::Client,
);

/// `UnsupportedGrantTypeException`.
pub const UNSUPPORTED_GRANT_TYPE: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\SsoOidc\\Exception\\UnsupportedGrantTypeException",
    HttpKind::Client,
);

/// The body of the response.
fn data(exception: &HttpException) -> PhpArray {
    exception.get_response().to_array(false).unwrap_or_default()
}

/// `$exception->getError()`.
#[must_use]
pub fn error(exception: &HttpException) -> Option<String> {
    json::string(&data(exception), "error")
}

/// `$exception->getError_description()`.
#[must_use]
pub fn error_description(exception: &HttpException) -> Option<String> {
    json::string(&data(exception), "error_description")
}

/// `$exception->getReason()` of an `AccessDeniedException` and an
/// `InvalidRequestException`; `None` for the other classes, which do not
/// have the method.
#[must_use]
pub fn reason(exception: &HttpException) -> Option<String> {
    let exists = if exception.class() == ACCESS_DENIED.class {
        access_denied_exception_reason::exists
    } else if exception.class() == INVALID_REQUEST.class {
        invalid_request_exception_reason::exists
    } else {
        return None;
    };
    json::enumeration(&data(exception), "reason", exists)
}
