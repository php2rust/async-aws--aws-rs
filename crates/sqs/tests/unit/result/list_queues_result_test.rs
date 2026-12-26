//! Upstream: async-aws/sqs tests/Unit/Result/ListQueuesResultTest.php

use php2rs_async_aws_sqs::input::ListQueuesRequest;
use php2rs_async_aws_sqs::result::ListQueuesResult;

use crate::support::{client, response};

#[test]
fn testListQueuesResult() {
    let result = ListQueuesResult::new(
        response(
            r#"{
    "QueueUrls": [
        "https://sqs.us-east-2.amazonaws.com/123456789012/MyQueue",
        "https://sqs.us-east-2.amazonaws.com/123456789012/MyQueue1648169377027",
        "https://sqs.us-east-2.amazonaws.com/123456789012/MyQueue1648169549830",
        "https://sqs.us-east-2.amazonaws.com/123456789012/MyQueue1648227401019",
        "https://sqs.us-east-2.amazonaws.com/123456789012/MyQueue1648248132466",
        "https://sqs.us-east-2.amazonaws.com/123456789012/MyQueue1649201932174",
        "https://sqs.us-east-2.amazonaws.com/123456789012/MyQueue2"
    ]
}"#,
        ),
        client(),
        ListQueuesRequest::default(),
    );
    assert!(
        result
            .get_queue_urls(false)
            .collect::<Result<Vec<_>, _>>()
            .unwrap()
            .contains(&"https://sqs.us-east-2.amazonaws.com/123456789012/MyQueue".to_owned())
    );
    assert!(
        result
            .get_iterator()
            .collect::<Result<Vec<_>, _>>()
            .unwrap()
            .contains(&"https://sqs.us-east-2.amazonaws.com/123456789012/MyQueue".to_owned())
    );
}
