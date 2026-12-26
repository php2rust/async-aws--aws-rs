//! Upstream: async-aws/core tests/HttpClient/AwsRetryStrategyTest.php

use php2rs_async_aws_core::Shared;
use php2rs_async_aws_core::http_client::{AwsRetryStrategy, DEFAULT_RETRY_STATUS_CODES};
use php2rs_compatibility_tools::value::Value;
use rstest::rstest;
use symfony_http_client::contracts::HttpClientInterface;
use symfony_http_client::mock_http_client::{MockHttpClient, ResponseFactory};
use symfony_http_client::response::AsyncContext;
use symfony_http_client::response::mock_response::MockResponse;
use symfony_http_client::retry::retry_strategy_interface::RetryStrategyInterface as _;

use crate::support::assoc;

fn get_context(status_code: i64) -> AsyncContext {
    let info = assoc([("http_code", Value::Int(status_code))]);
    let response = MockResponse::new("", info.clone());
    AsyncContext::standalone(
        None,
        Shared::new(MockHttpClient::new(ResponseFactory::None, None))
            as Shared<dyn HttpClientInterface>,
        response,
        info,
        None,
        0,
    )
}

#[rstest]
#[case::d0(Some(false), 200, None)]
#[case::d1(Some(true), 429, None)]
#[case::d2(None, 400, None)]
#[case::d3(Some(false), 400, Some("this is invalid"))]
#[case::d4(Some(false), 400, Some(r#"{"__type": "RandomError"}"#))]
#[case::d5(Some(true), 400, Some(r#"{"__type": "RequestLimitExceeded"}"#))]
fn testShouldRetry(
    #[case] expected: Option<bool>,
    #[case] status_code: i64,
    #[case] response: Option<&str>,
) {
    let strategy =
        AwsRetryStrategy::new(&DEFAULT_RETRY_STATUS_CODES, 1000, 2.0, 0, 0.1, None).unwrap();
    let context = get_context(status_code);
    assert_eq!(
        expected,
        strategy
            .should_retry(&context, response.map(str::as_bytes), None)
            .unwrap()
    );
}
