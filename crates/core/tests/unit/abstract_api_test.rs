//! Upstream: async-aws/core tests/Unit/AbstractApiTest.php

use php2rs_async_aws_core::Shared;
use php2rs_async_aws_core::abstract_api::{
    AbstractApi, ApiDefinition, EndpointMetadata, Endpoints,
};
use php2rs_async_aws_core::configuration::{Configuration, DEFAULT_REGION};
use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::request::Request;
use php2rs_async_aws_core::request_context::RequestContext;
use php2rs_async_aws_core::stream;
use php2rs_compatibility_tools::value::PhpArray;
use symfony_http_client::mock_http_client::{MockHttpClient, ResponseFactory, Returned};
use symfony_http_client::response::mock_response::MockResponse;

use crate::support::{assoc, endpoint, s};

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

    fn discover_endpoints(&self, _api: &AbstractApi, _region: Option<&str>) -> Result<Endpoints> {
        Ok(vec![endpoint(
            "https://foobar.discovered.amazonaws.com",
            3600,
        )])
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

#[test]
fn testDiscoveredEndpoint() {
    let http_client = Shared::new(MockHttpClient::new(
        ResponseFactory::callback(|method, url, _options| {
            assert_eq!("GET", method);
            assert_eq!(b"https://foobar.discovered.amazonaws.com/foo", url);
            Ok(Returned::from(MockResponse::new("", PhpArray::new())))
        }),
        None,
    ));
    let configuration = assoc([
        ("region", s("eu-west-1")),
        ("accessKeyId", s("key")),
        ("accessKeySecret", s("secret")),
    ]);
    let api = AbstractApi::new(
        Configuration::create(&configuration).unwrap(),
        None,
        Some(http_client.clone()),
        None,
        Box::new(DummyApi),
    )
    .unwrap();

    let request = Request::new("GET", "/foo", vec![], vec![], stream::create(None), "");
    let context = RequestContext {
        requires_endpoint_discovery: true,
        ..RequestContext::default()
    };
    let response = api.get_response(request, Some(context)).unwrap();
    response.cancel().unwrap();
    assert_eq!(1, http_client.get_requests_count());
}
