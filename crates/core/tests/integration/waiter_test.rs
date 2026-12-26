//! Upstream uses the S3 client. The port has none, so the tests use the
//! `queueExists()` waiter of the SQS client, with the same closed port.
//!
//! Upstream: async-aws/core tests/Integration/WaiterTest.php

use php2rs_async_aws_core::Shared;
use php2rs_async_aws_core::configuration::Configuration;
use php2rs_async_aws_core::credentials::NullProvider;
use php2rs_async_aws_core::exception::{Error, Result};

use php2rs_async_aws_sqs::SqsClient;
use php2rs_async_aws_sqs::input::GetQueueUrlRequest;
use php2rs_async_aws_sqs::result::QueueExistsWaiter;
use php2rs_compatibility_tools::value::Value;
use symfony_http_client::http_client::HttpClient;

use crate::support::{assoc, s};

fn waiter() -> QueueExistsWaiter {
    let http_client = HttpClient::create(assoc([("timeout", Value::Int(5))]), 6, 50).unwrap();
    let configuration = assoc([("endpoint", s("http://127.0.0.1:10"))]);
    let client = SqsClient::new(
        Configuration::create(&configuration).unwrap(),
        Some(Box::new(NullProvider)),
        Some(Shared::new(http_client)),
        None,
    )
    .unwrap();
    let input = GetQueueUrlRequest {
        queue_name: Some("test".to_owned()),
        ..GetQueueUrlRequest::default()
    };
    client.queue_exists(&input).unwrap()
}

fn assert_network_exception(result: Result<bool>) {
    let error = result.unwrap_err();
    assert!(matches!(error, Error::Network { .. }), "{error}");
}

#[test]
fn testWaiterException() {
    assert_network_exception(waiter().is_success());
}

#[test]
fn testWaiterThrowOnce() {
    let result = waiter();
    assert_network_exception(result.is_success());
    // The drop of the waiter does not throw again.
    drop(result);
}

#[test]
fn testWaiterThrowOnRetry() {
    let result = waiter();
    assert_network_exception(result.is_success());
    assert_network_exception(result.is_success());
}

#[test]
fn testWaiterThrowOnWait() {
    let result = waiter();
    assert_network_exception(result.is_success());
    assert_network_exception(result.wait(None, None));
}
