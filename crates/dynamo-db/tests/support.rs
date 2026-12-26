//! Shared test helpers: mocked responses and the client of the client
//! tests.
//!
//! Upstream: none

use php2rs_async_aws_core::Shared;
use php2rs_async_aws_core::configuration::Configuration;
use php2rs_async_aws_core::credentials::NullProvider;
use php2rs_async_aws_core::response::Response;
use php2rs_async_aws_core::test::SimpleMockedResponse;
use php2rs_async_aws_dynamo_db::DynamoDbClient;
use php2rs_compatibility_tools::value::PhpArray;
use php2rs_php_fig_log::NullLogger;
use symfony_http_client::contracts::HttpClientInterface as _;
use symfony_http_client::mock_http_client::{MockHttpClient, ResponseFactory};

/// `new Response($client->request('POST', 'http://localhost'), $client,
/// new NullLogger())` for a client that answers with `content`.
pub fn response(content: &str) -> Response {
    let mocked = SimpleMockedResponse::new(content, &[], 200);
    let client = Shared::new(MockHttpClient::new(
        ResponseFactory::response(mocked.mock()),
        None,
    ));
    let http_response = client
        .request("POST", b"http://localhost", PhpArray::new())
        .unwrap();
    Response::new(
        http_response,
        client,
        Shared::new(NullLogger),
        None,
        false,
        Vec::new(),
    )
}

/// `new DynamoDbClient([], new NullProvider(), new MockHttpClient())`.
pub fn client() -> DynamoDbClient {
    DynamoDbClient::new(
        Configuration::create(&PhpArray::new()).unwrap(),
        Some(Box::new(NullProvider)),
        Some(Shared::new(MockHttpClient::new(
            ResponseFactory::None,
            None,
        ))),
        None,
    )
    .unwrap()
}

/// `$map[$name]`.
pub fn entry<'a, T>(map: &'a [(String, T)], name: &str) -> &'a T {
    &map.iter().find(|(key, _)| key == name).unwrap().1
}
