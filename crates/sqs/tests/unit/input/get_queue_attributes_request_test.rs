//! Upstream: async-aws/sqs tests/Unit/Input/GetQueueAttributesRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_sqs::input::GetQueueAttributesRequest;

#[test]
fn testRequest() {
    let input = GetQueueAttributesRequest {
        queue_url: Some("queueUrl".to_owned()),
        attribute_names: Some(vec![
            "VisibilityTimeout".to_owned(),
            "DelaySeconds".to_owned(),
            "ReceiveMessageWaitTimeSeconds".to_owned(),
        ]),
        ..GetQueueAttributesRequest::default()
    };
    let expected = r#"
    POST / HTTP/1.0
    Content-Type: application/x-amz-json-1.0
    x-amz-target: AmazonSQS.GetQueueAttributes
    Accept: application/json

    {
        "QueueUrl": "queueUrl",
        "AttributeNames": ["VisibilityTimeout", "DelaySeconds", "ReceiveMessageWaitTimeSeconds"]
    }"#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
