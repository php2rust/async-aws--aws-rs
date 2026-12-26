//! Upstream: async-aws/sqs tests/Unit/Input/DeleteMessageBatchRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_sqs::input::DeleteMessageBatchRequest;
use php2rs_async_aws_sqs::value_object::DeleteMessageBatchRequestEntry;

#[test]
fn testRequest() {
    let input = DeleteMessageBatchRequest {
        queue_url: Some("queueUrl".to_owned()),
        entries: Some(vec![DeleteMessageBatchRequestEntry {
            id: "qwertyuiop".to_owned(),
            receipt_handle: "MbZj6wDWli+JvwwJaBV+3dcjk2YW2vA3+STFFljT".to_owned(),
        }]),
        ..DeleteMessageBatchRequest::default()
    };
    let expected = r#"
            POST / HTTP/1.0
            Content-Type: application/x-amz-json-1.0
            x-amz-target: AmazonSQS.DeleteMessageBatch
            Accept: application/json

            {
                "QueueUrl": "queueUrl",
                "Entries": [
                    {
                        "Id": "qwertyuiop",
                        "ReceiptHandle": "MbZj6wDWli+JvwwJaBV+3dcjk2YW2vA3+STFFljT"
                    }
                ]
            }"#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
