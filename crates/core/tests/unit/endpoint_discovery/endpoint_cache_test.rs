//! Upstream: async-aws/core tests/Unit/EndpointDiscovery/EndpointCacheTest.php

use php2rs_async_aws_core::endpoint_discovery::EndpointCache;

use crate::support::endpoint;

#[test]
fn testAddEndpoints() {
    let mut cache = EndpointCache::default();
    let r1 = Some("r1");
    let r2 = Some("r2");

    cache
        .add_endpoints(r1, &[endpoint("foo.com", -10)])
        .unwrap();
    assert_eq!(None, cache.get_active_endpoint(r1));
    assert_eq!(
        Some("https://foo.com"),
        cache.get_expired_endpoint(r1).as_deref()
    );

    cache
        .add_endpoints(r1, &[endpoint("bar.com", -1), endpoint("bar.com", -2)])
        .unwrap();
    assert_eq!(None, cache.get_active_endpoint(r1));
    assert_eq!(
        Some("https://bar.com"),
        cache.get_expired_endpoint(r1).as_deref()
    );

    cache.add_endpoints(r2, &[endpoint("qux.com", 10)]).unwrap();
    assert_eq!(None, cache.get_active_endpoint(r1));
    assert_eq!(
        Some("https://qux.com"),
        cache.get_active_endpoint(r2).as_deref()
    );

    cache
        .add_endpoints(
            r2,
            &[endpoint("foofoo.com", 20), endpoint("barfoo.com", 15)],
        )
        .unwrap();
    assert_eq!(
        Some("https://foofoo.com"),
        cache.get_active_endpoint(r2).as_deref()
    );

    cache.remove_endpoint("https://foofoo.com").unwrap();
    assert_eq!(
        Some("https://barfoo.com"),
        cache.get_active_endpoint(r2).as_deref()
    );
}
