//! Upstream: async-aws/core tests/Unit/AbstractApiTest.php

use php2rs_async_aws_core::abstract_api::{AbstractApi, ApiDefinition, EndpointMetadata};
use php2rs_async_aws_core::configuration::{Configuration, DEFAULT_REGION};
use php2rs_async_aws_core::exception::Result;
use php2rs_compatibility_tools::value::PhpArray;

use crate::support::{assoc, s};

/// `DummyApi`'s overrides.
struct DummyApi;

impl ApiDefinition for DummyApi {
    fn class(&self) -> &'static str {
        "AsyncAws\\Core\\Tests\\Unit\\DummyApi"
    }

    fn service_code(&self) -> &'static str {
        "foobar"
    }

    fn get_endpoint_metadata(&self, region: Option<&str>) -> Result<EndpointMetadata> {
        let region = region.unwrap_or(DEFAULT_REGION);
        Ok(EndpointMetadata {
            endpoint: format!("https://foobar.{region}.amazonaws.com"),
            sign_region: region.to_owned(),
            sign_service: "foobar".to_owned(),
            sign_versions: vec!["v4".to_owned()],
        })
    }
}

fn dummy_api(configuration: &PhpArray) -> AbstractApi {
    AbstractApi::new(
        Configuration::create(configuration).unwrap(),
        None,
        None,
        None,
        Box::new(DummyApi),
    )
    .unwrap()
}

#[test]
fn testGetEndpointRegion() {
    let api = dummy_api(&PhpArray::new());

    // Use default region
    let endpoint = api.get_endpoint("/some/path", &Vec::new(), None).unwrap();
    assert_eq!("https://foobar.us-east-1.amazonaws.com/some/path", endpoint);

    let endpoint = api
        .get_endpoint("/some/path", &Vec::new(), Some("eu-central-1"))
        .unwrap();
    assert_eq!(
        "https://foobar.eu-central-1.amazonaws.com/some/path",
        endpoint
    );

    // Use region from config
    let api = dummy_api(&assoc([("region", s("eu-north-1"))]));
    let endpoint = api.get_endpoint("/some/path", &Vec::new(), None).unwrap();
    assert_eq!(
        "https://foobar.eu-north-1.amazonaws.com/some/path",
        endpoint
    );

    let endpoint = api
        .get_endpoint("/some/path", &Vec::new(), Some("eu-central-1"))
        .unwrap();
    assert_eq!(
        "https://foobar.eu-central-1.amazonaws.com/some/path",
        endpoint
    );
}
