//! Upstream: async-aws/sns tests/Unit/SnsClientTest.php

use async_aws_sns::input::PublishInput;

use crate::support::client;

#[test]
fn testPublish() {
    let input = PublishInput {
        message: Some("change me".to_owned()),
        ..PublishInput::default()
    };
    let result = client().publish(&input).unwrap();

    assert!(!result.base().info().unwrap().resolved);
}
