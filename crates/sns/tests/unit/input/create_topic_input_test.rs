//! Upstream: async-aws/sns tests/Unit/Input/CreateTopicInputTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_sns::input::CreateTopicInput;

#[test]
fn testRequest() {
    let input = CreateTopicInput {
        name: Some("My-Topic".to_owned()),
        ..CreateTopicInput::default()
    };
    let expected = r"
            POST / HTTP/1.0
            Content-Type: application/x-www-form-urlencoded

            Action=CreateTopic
            &Name=My-Topic
            &Version=2010-03-31
        ";

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
