//! Upstream: async-aws/sqs tests/Unit/Input/AddPermissionRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_sqs::input::AddPermissionRequest;

#[test]
fn testRequest() {
    let input = AddPermissionRequest {
        queue_url: Some("https://sqs.us-east-1.amazonaws.com/177715257436/MyQueue/".to_owned()),
        label: Some("MyLabel".to_owned()),
        aws_account_ids: Some(vec!["177715257436".to_owned(), "111111111111".to_owned()]),
        actions: Some(vec!["SendMessage".to_owned(), "ReceiveMessage".to_owned()]),
        ..AddPermissionRequest::default()
    };
    let expected = r#"
            POST / HTTP/1.0
            Content-Type: application/x-amz-json-1.0
            x-amz-target: AmazonSQS.AddPermission
            Accept: application/json

            {
                "QueueUrl": "https://sqs.us-east-1.amazonaws.com/177715257436/MyQueue/",
                "Label": "MyLabel",
                "Actions": ["SendMessage", "ReceiveMessage"],
                "AWSAccountIds": ["177715257436", "111111111111"]
            }"#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
