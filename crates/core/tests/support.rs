//! Shared test helpers: PHP arrays, mocked responses and the lock for
//! tests that change `$_SERVER`.
//!
//! Upstream: none

use std::sync::{Mutex, MutexGuard};

use php2rs_async_aws_core::Shared;
use php2rs_async_aws_core::response::Response;
use php2rs_async_aws_core::test::SimpleMockedResponse;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};
use php2rs_php_fig_log::NullLogger;
use symfony_http_client::contracts::HttpClientInterface as _;
use symfony_http_client::mock_http_client::{FactoryItem, MockHttpClient, ResponseFactory};

/// An array with string keys.
pub fn assoc<'a>(entries: impl IntoIterator<Item = (&'a str, Value)>) -> PhpArray {
    let mut array = PhpArray::new();
    for (key, value) in entries {
        array.insert(Key::from(key), value);
    }
    array
}

/// A string value.
pub fn s(value: &str) -> Value {
    Value::from(value)
}

/// `new Response($client->request('POST', 'http://localhost'), $client,
/// new NullLogger())` for a client that answers `responses` in turn.
pub fn responses(responses: &[Shared<SimpleMockedResponse>]) -> Vec<Response> {
    let items: Vec<FactoryItem> = responses
        .iter()
        .map(|response| FactoryItem::from(response.mock()))
        .collect();
    let client = Shared::new(MockHttpClient::new(ResponseFactory::sequence(items), None));
    responses
        .iter()
        .map(|_| {
            let http_response = client
                .request("POST", b"http://localhost", PhpArray::new())
                .unwrap();
            Response::new(
                http_response,
                client.clone(),
                Shared::new(NullLogger),
                None,
                false,
                Vec::new(),
            )
        })
        .collect()
}

/// [`responses`] for one response.
pub fn response(content: &str, status: i64) -> Response {
    responses(&[SimpleMockedResponse::new(content, &[], status)])
        .pop()
        .unwrap()
}

static SERVER: Mutex<()> = Mutex::new(());

/// Serializes the tests that read or change `$_SERVER`.
pub fn server_lock() -> MutexGuard<'static, ()> {
    SERVER.lock().unwrap()
}
