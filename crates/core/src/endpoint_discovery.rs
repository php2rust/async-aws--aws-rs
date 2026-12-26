//! Endpoint discovery: the endpoints that a service gives for a region,
//! kept until they expire.
//!
//! Upstream: async-aws/core src/EndpointDiscovery/EndpointCache.php src/EndpointDiscovery/EndpointInterface.php

use std::cmp::Reverse;
use std::collections::HashMap;

use php2rs_compatibility_tools::date::DateTimeImmutable;
use php2rs_compatibility_tools::value::url;

use crate::exception::{Error, Result};

/// `EndpointInterface`: an endpoint that a service gave.
pub trait EndpointInterface {
    /// `getAddress()`.
    fn get_address(&self) -> &str;

    /// `getCachePeriodInMinutes()`.
    fn get_cache_period_in_minutes(&self) -> i64;
}

/// Endpoints and the times at which they expire, in the order of PHP's
/// array.
type Endpoints = Vec<(String, i64)>;

/// The most expired endpoints of a region that stay.
const MAX_EXPIRED: usize = 100;

/// `EndpointCache`.
#[derive(Debug, Clone, Default)]
pub struct EndpointCache {
    endpoints: HashMap<String, Endpoints>,
    expired: HashMap<String, Endpoints>,
}

fn set(endpoints: &mut Endpoints, address: String, expires_at: i64) {
    match endpoints.iter_mut().find(|(known, _)| *known == address) {
        Some(entry) => entry.1 = expires_at,
        None => endpoints.push((address, expires_at)),
    }
}

fn now() -> i64 {
    DateTimeImmutable::now().get_timestamp()
}

impl EndpointCache {
    /// `addEndpoints($region, $endpoints)`.
    ///
    /// # Errors
    ///
    /// A `LogicException` for an address without a host.
    pub fn add_endpoints(
        &mut self,
        region: Option<&str>,
        endpoints: &[Box<dyn EndpointInterface>],
    ) -> Result<()> {
        let now = now();
        let known = self
            .endpoints
            .entry(region.unwrap_or_default().to_owned())
            .or_default();
        for endpoint in endpoints {
            let expires_at = now + endpoint.get_cache_period_in_minutes() * 60;
            set(known, sanitize(endpoint.get_address())?, expires_at);
        }
        known.sort_by_key(|(_, expires_at)| Reverse(*expires_at));
        Ok(())
    }

    /// `removeEndpoint($endpoint)`, from all regions.
    ///
    /// # Errors
    ///
    /// A `LogicException` for an address without a host.
    pub fn remove_endpoint(&mut self, endpoint: &str) -> Result<()> {
        let endpoint = sanitize(endpoint)?;
        for endpoints in self.endpoints.values_mut().chain(self.expired.values_mut()) {
            endpoints.retain(|(known, _)| *known != endpoint);
        }
        Ok(())
    }

    /// `getActiveEndpoint($region)`.
    pub fn get_active_endpoint(&mut self, region: Option<&str>) -> Option<String> {
        let region = region.unwrap_or_default();
        let now = now();
        let endpoints = self.endpoints.get_mut(region)?;
        while let Some((_, expires_at)) = endpoints.first() {
            if *expires_at >= now {
                break;
            }
            let (endpoint, expires_at) = endpoints.remove(0);
            let expired = self.expired.entry(region.to_owned()).or_default();
            let surplus = expired.len().saturating_sub(MAX_EXPIRED);
            expired.drain(..surplus);
            set(expired, endpoint, expires_at);
        }
        endpoints.first().map(|(endpoint, _)| endpoint.clone())
    }

    /// `getExpiredEndpoint($region)`: the one that expired last.
    #[must_use]
    pub fn get_expired_endpoint(&self, region: Option<&str>) -> Option<String> {
        let expired = self.expired.get(region.unwrap_or_default())?;
        expired.last().map(|(endpoint, _)| endpoint.clone())
    }
}

/// `sanitizeEndpoint($address)`: scheme, host and path. As in PHP, a port
/// is lost.
fn sanitize(address: &str) -> Result<String> {
    let text = |part: Vec<u8>| String::from_utf8_lossy(&part).into_owned();
    let parsed = url::parse_url(address.as_bytes()).unwrap_or_default();
    let scheme = parsed.scheme.map_or_else(|| "https".to_owned(), text);
    let path = parsed.path.map(text);
    let (host, path) = match (parsed.host.map(text), path) {
        (Some(host), path) => (host, path.unwrap_or_default()),
        // Without a scheme, the host is the start of the path.
        (None, Some(path)) => match path.split_once('/') {
            Some((host, path)) => (host.to_owned(), path.to_owned()),
            None => (path, String::new()),
        },
        (None, None) => {
            return Err(Error::logic(format!(
                "The supplied endpoint \"{address}\" is invalid."
            )));
        }
    };
    let endpoint = format!("{scheme}://{host}/{}", path.trim_start_matches('/'));
    Ok(endpoint.trim_end_matches('/').to_owned())
}
