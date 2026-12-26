//! Upstream: async-aws/sns tests/Unit/Input/SubscribeInputTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_sns::input::SubscribeInput;

#[test]
fn testRequest() {
    let input = SubscribeInput {
        topic_arn: Some("arn:aws:sns:us-west-2:123456789012:MyTopic".to_owned()),
        endpoint: Some("arn:aws:sqs:us-west-2:123456789012:MyQueue".to_owned()),
        protocol: Some("sqs".to_owned()),
        ..SubscribeInput::default()
    };
    let expected = r"
            POST / HTTP/1.0
            Content-Type: application/x-www-form-urlencoded

            Action=Subscribe
            &TopicArn=arn%3Aaws%3Asns%3Aus-west-2%3A123456789012%3AMyTopic
            &Endpoint=arn%3Aaws%3Asqs%3Aus-west-2%3A123456789012%3AMyQueue
            &Protocol=sqs
            &Version=2010-03-31
        ";

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
