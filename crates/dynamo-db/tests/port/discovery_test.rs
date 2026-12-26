//! Endpoint discovery with `describeEndpoints()`.
//!
//! Upstream: none

use std::sync::Mutex;

use php2rs_async_aws_core::Shared;
use php2rs_async_aws_core::configuration::Configuration;
use php2rs_async_aws_core::credentials::NullProvider;
use php2rs_async_aws_dynamo_db::DynamoDbClient;
use php2rs_async_aws_dynamo_db::input::ListTablesInput;
use php2rs_compatibility_tools::value::PhpArray;
use symfony_http_client::mock_http_client::{MockHttpClient, ResponseFactory, Returned};
use symfony_http_client::response::mock_response::MockResponse;

#[test]
fn an_operation_uses_the_endpoint_that_the_service_gives() {
    let urls = Shared::new(Mutex::new(Vec::new()));
    let seen = urls.clone();
    let http_client = MockHttpClient::new(
        ResponseFactory::callback(move |_method, url, _options| {
            let mut seen = seen.lock().unwrap();
            seen.push(String::from_utf8(url.to_vec()).unwrap());
            let content = if seen.len() == 1 {
                r#"{"Endpoints": [{"Address": "found.example.com", "CachePeriodInMinutes": 5}]}"#
            } else {
                r#"{"TableNames": []}"#
            };
            drop(seen);
            Ok(Returned::from(MockResponse::new(content, PhpArray::new())))
        }),
        None,
    );
    let client = DynamoDbClient::new(
        Configuration::from_options([
            ("region", Some("eu-west-1")),
            ("endpointDiscoveryEnabled", Some("1")),
        ]),
        Some(Box::new(NullProvider)),
        Some(Shared::new(http_client)),
        None,
    )
    .unwrap();
    for _ in 0..2 {
        let result = client.list_tables(&ListTablesInput::default()).unwrap();
        result.base().resolve(None).unwrap();
    }
    assert_eq!(
        *urls.lock().unwrap(),
        [
            "https://dynamodb.eu-west-1.amazonaws.com/",
            "https://found.example.com/",
            "https://found.example.com/"
        ]
    );
}
