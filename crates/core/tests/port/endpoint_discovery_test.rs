//! What a client does when a service gives no endpoint, and when it
//! refuses one.
//!
//! Upstream: none

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use php2rs_async_aws_core::abstract_api::{
    AbstractApi, ApiDefinition, EndpointMetadata, Endpoints,
};
use php2rs_async_aws_core::configuration::Configuration;
use php2rs_async_aws_core::credentials::NullProvider;
use php2rs_async_aws_core::endpoint_discovery::EndpointCache;
use php2rs_async_aws_core::exception::{Error, Result};
use php2rs_async_aws_core::request::Request;
use php2rs_async_aws_core::request_context::RequestContext;
use php2rs_async_aws_core::response::Response;
use php2rs_async_aws_core::{Shared, stream};
use php2rs_compatibility_tools::value::{PhpArray, Value};
use symfony_http_client::mock_http_client::{MockHttpClient, ResponseFactory, Returned};
use symfony_http_client::response::mock_response::MockResponse;

use crate::support::{assoc, endpoint, s};

/// A service that gives `addresses`, one for each question.
#[derive(Default)]
pub struct Service {
    addresses: &'static [&'static str],
    questions: Shared<AtomicUsize>,
}

impl ApiDefinition for Service {
    fn class(&self) -> &'static str {
        "Service"
    }

    fn service_code(&self) -> &'static str {
        "service"
    }

    fn get_endpoint_metadata(&self, _region: Option<&str>) -> Result<EndpointMetadata> {
        Ok(EndpointMetadata {
            endpoint: "https://regional.example.com".to_owned(),
            sign_region: "us-east-1".to_owned(),
            sign_service: "service".to_owned(),
            sign_versions: vec!["v4".to_owned()],
        })
    }

    fn discover_endpoints(&self, _api: &AbstractApi, _region: Option<&str>) -> Result<Endpoints> {
        let question = self.questions.fetch_add(1, Ordering::SeqCst);
        let address = self.addresses.get(question);
        let address = address.ok_or_else(|| Error::runtime("No endpoint."))?;
        Ok(vec![endpoint(address, 10)])
    }
}

struct Fixture {
    api: AbstractApi,
    questions: Shared<AtomicUsize>,
    urls: Shared<Mutex<Vec<String>>>,
}

fn fixture(options: &[(&str, &str)], addresses: &'static [&'static str], status: i64) -> Fixture {
    let urls = Shared::new(Mutex::new(Vec::new()));
    let seen = urls.clone();
    let http_client = MockHttpClient::new(
        ResponseFactory::callback(move |_method, url, _options| {
            seen.lock()
                .unwrap()
                .push(String::from_utf8(url.to_vec()).unwrap());
            let error = r#"{"message": "no", "__type": "InvalidEndpointException"}"#;
            Ok(Returned::from(MockResponse::new(
                if status == 200 { "" } else { error },
                assoc([("http_code", Value::Int(status))]),
            )))
        }),
        None,
    );
    let service = Service {
        addresses,
        questions: Shared::default(),
    };
    let questions = service.questions.clone();
    let options = assoc(options.iter().map(|(name, value)| (*name, s(value))));
    let api = AbstractApi::new(
        Configuration::create(&options).unwrap(),
        Some(Box::new(NullProvider)),
        Some(Shared::new(http_client)),
        None,
        Box::new(service),
    )
    .unwrap();
    Fixture {
        api,
        questions,
        urls,
    }
}

impl Fixture {
    fn send(&self, uri: &str, required: bool) -> Result<Response> {
        let context = RequestContext {
            uses_endpoint_discovery: true,
            requires_endpoint_discovery: required,
            ..RequestContext::default()
        };
        let query = vec![("a".to_owned(), "b".into())];
        let request = Request::new("GET", uri, query, vec![], stream::create(None), "");
        self.api.get_response(request, Some(context))
    }

    fn urls(&self) -> Vec<String> {
        self.urls.lock().unwrap().clone()
    }
}

const ENABLED: &[(&str, &str)] = &[("endpointDiscoveryEnabled", "true")];

#[test]
fn an_operation_can_discover_when_the_option_is_on() {
    let fixture = fixture(ENABLED, &["found.example.com/base/"], 200);
    fixture.send("/x", false).unwrap();
    fixture.send("/x", false).unwrap();
    assert_eq!(fixture.urls(), ["https://found.example.com/base/x?a=b"; 2]);
    assert_eq!(fixture.questions.load(Ordering::SeqCst), 1);
}

#[test]
fn an_operation_does_not_discover_without_the_option_or_with_an_endpoint() {
    for (options, url) in [
        (&[][..], "https://regional.example.com/x?a=b"),
        (
            &[
                ("endpointDiscoveryEnabled", "true"),
                ("endpoint", "https://own.example.com"),
            ][..],
            "https://own.example.com/x?a=b",
        ),
    ] {
        let fixture = fixture(options, &["found.example.com"], 200);
        fixture.send("/x", false).unwrap();
        assert_eq!(fixture.urls(), [url]);
        assert_eq!(fixture.questions.load(Ordering::SeqCst), 0);
    }
}

#[test]
fn a_failed_discovery_uses_the_regional_endpoint() {
    let fixture = fixture(ENABLED, &[], 200);
    fixture.send("/x", false).unwrap();
    assert_eq!(fixture.urls(), ["https://regional.example.com/x?a=b"]);
}

#[test]
fn a_required_discovery_that_fails_is_an_error() {
    let error = fixture(ENABLED, &[], 200).send("/x", true).unwrap_err();
    assert_eq!(
        error.get_message(),
        "The Client \"Service\" failed to fetch the endpoint."
    );
}

/// As in PHP, this works for the URI `/` only: the cache looks for the URL
/// of the request, with its path.
#[test]
fn a_refused_endpoint_is_asked_again() {
    let fixture = fixture(ENABLED, &["one.example.com", "two.example.com"], 421);
    fixture.send("/", false).unwrap().resolve(None).unwrap_err();
    fixture.send("/", false).unwrap().resolve(None).unwrap_err();
    assert_eq!(
        fixture.urls(),
        [
            "https://one.example.com/?a=b",
            "https://two.example.com/?a=b"
        ]
    );
}

#[test]
fn an_address_has_a_scheme_and_a_host() {
    let mut cache = EndpointCache::default();
    for (address, expected) in [
        ("http://a.example.com/b/", "http://a.example.com/b"),
        ("a.example.com/b", "https://a.example.com/b"),
        // As in PHP, the port is lost.
        ("https://a.example.com:8443", "https://a.example.com"),
    ] {
        cache
            .add_endpoints(Some(address), &[endpoint(address, 1)])
            .unwrap();
        let active = cache.get_active_endpoint(Some(address));
        assert_eq!(active.as_deref(), Some(expected));
    }
    let error = cache.remove_endpoint("http://").unwrap_err();
    assert_eq!(
        error.get_message(),
        "The supplied endpoint \"http://\" is invalid."
    );
}

#[test]
fn a_service_without_discovery_says_so() {
    struct Plain;
    impl ApiDefinition for Plain {
        fn class(&self) -> &'static str {
            "Plain"
        }
        fn service_code(&self) -> &'static str {
            "plain"
        }
        fn get_endpoint_metadata(&self, region: Option<&str>) -> Result<EndpointMetadata> {
            Service::default().get_endpoint_metadata(region)
        }
    }
    let api = AbstractApi::new(
        Configuration::create(&PhpArray::new()).unwrap(),
        Some(Box::new(NullProvider)),
        None,
        None,
        Box::new(Plain),
    )
    .unwrap();
    let error = Plain.discover_endpoints(&api, None).err().unwrap();
    assert_eq!(
        error.get_message(),
        "The Client \"Plain\" must implement the \"discoverEndpoints\" method."
    );
}
