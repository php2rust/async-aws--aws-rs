//! Upstream: async-aws/sns tests/Unit/Input/DeleteTopicInputTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_sns::input::DeleteTopicInput;

#[test]
fn testRequest() {
    let input = DeleteTopicInput {
        topic_arn: Some("arn:aws:sns:us-east-2:123456789012:My-Topic".to_owned()),
        ..DeleteTopicInput::default()
    };
    let expected = r"
            POST / HTTP/1.0
            Content-Type: application/x-www-form-urlencoded

            Action=DeleteTopic
            &TopicArn=arn%3Aaws%3Asns%3Aus-east-2%3A123456789012%3AMy-Topic
            &Version=2010-03-31
        ";

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
