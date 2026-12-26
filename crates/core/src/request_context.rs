//! `RequestContext`: what an operation adds to its request: the
//! operation name, the region, dates for the signer and the exception
//! classes of the service's error codes.
//!
//! Upstream: async-aws/core src/RequestContext.php

use php2rs_compatibility_tools::date::DateTimeImmutable;

use crate::exception::HttpExceptionClass;

/// `RequestContext`, built from its options as fields.
#[derive(Debug, Clone, Default)]
#[expect(clippy::struct_excessive_bools, reason = "the flags of the PHP class")]
pub struct RequestContext {
    /// `operation`.
    pub operation: Option<String>,
    /// `region`.
    pub region: Option<String>,
    /// `expirationDate`, for a presigned URL.
    pub expiration_date: Option<DateTimeImmutable>,
    /// `currentDate`, instead of now.
    pub current_date: Option<DateTimeImmutable>,
    /// `exceptionMapping`: the exception class of an AWS error code, or of
    /// `http_status_code_<code>`.
    pub exception_mapping: Vec<(&'static str, HttpExceptionClass)>,
    /// `usesEndpointDiscovery`.
    pub uses_endpoint_discovery: bool,
    /// `requiresEndpointDiscovery`.
    pub requires_endpoint_discovery: bool,
}

impl RequestContext {
    /// `getOperation()`.
    #[must_use]
    pub fn get_operation(&self) -> Option<&str> {
        self.operation.as_deref()
    }

    /// `getRegion()`.
    #[must_use]
    pub fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    /// `getExpirationDate()`.
    #[must_use]
    pub const fn get_expiration_date(&self) -> Option<&DateTimeImmutable> {
        self.expiration_date.as_ref()
    }

    /// `getCurrentDate()`.
    #[must_use]
    pub const fn get_current_date(&self) -> Option<&DateTimeImmutable> {
        self.current_date.as_ref()
    }

    /// `getExceptionMapping()`.
    #[must_use]
    pub fn get_exception_mapping(&self) -> &[(&'static str, HttpExceptionClass)] {
        &self.exception_mapping
    }

    /// `usesEndpointDiscovery()`.
    #[must_use]
    pub const fn uses_endpoint_discovery(&self) -> bool {
        self.uses_endpoint_discovery
    }

    /// `requiresEndpointDiscovery()`.
    #[must_use]
    pub const fn requires_endpoint_discovery(&self) -> bool {
        self.requires_endpoint_discovery
    }
}
