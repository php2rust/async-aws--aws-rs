//! `Endpoint`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/Endpoint.php

use php2rs_async_aws_core::endpoint_discovery::EndpointInterface;

/// `Endpoint`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Endpoint {
    /// `Address`.
    pub address: String,
    /// `CachePeriodInMinutes`.
    pub cache_period_in_minutes: i64,
}

impl Endpoint {
    /// `getAddress()`.
    #[must_use]
    pub fn get_address(&self) -> &str {
        &self.address
    }

    /// `getCachePeriodInMinutes()`.
    #[must_use]
    pub const fn get_cache_period_in_minutes(&self) -> i64 {
        self.cache_period_in_minutes
    }
}

impl EndpointInterface for Endpoint {
    fn get_address(&self) -> &str {
        &self.address
    }

    fn get_cache_period_in_minutes(&self) -> i64 {
        self.cache_period_in_minutes
    }
}
