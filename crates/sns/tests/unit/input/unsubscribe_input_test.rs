//! Upstream: async-aws/sns tests/Unit/Input/UnsubscribeInputTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_sns::input::UnsubscribeInput;

#[test]
fn testRequest() {
    let input = UnsubscribeInput {
        subscription_arn: Some(
            "arn:aws:sns:us-east-2:123456789012:My-Topic:80289ba6-0fd4-4079-afb4-ce8c8260f0ca"
                .to_owned(),
        ),
        ..UnsubscribeInput::default()
    };
    let expected = r"
            POST / HTTP/1.0
            Content-Type: application/x-www-form-urlencoded

            Action=Unsubscribe
            &SubscriptionArn=arn%3Aaws%3Asns%3Aus-east-2%3A123456789012%3AMy-Topic%3A80289ba6-0fd4-4079-afb4-ce8c8260f0ca
            &Version=2010-03-31
        ";

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
