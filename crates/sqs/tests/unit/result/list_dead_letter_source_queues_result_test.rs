//! Upstream: async-aws/sqs tests/Unit/Result/ListDeadLetterSourceQueuesResultTest.php

use php2rs_async_aws_sqs::input::ListDeadLetterSourceQueuesRequest;
use php2rs_async_aws_sqs::result::ListDeadLetterSourceQueuesResult;

use crate::support::{client, response};

#[test]
fn testListDeadLetterSourceQueuesResult() {
    let result = ListDeadLetterSourceQueuesResult::new(
        response(
            r#"        {
            "queueUrls": [
                "https://sqs.us-east-1.amazonaws.com/123456789012/MySourceQueue"
            ]
        }"#,
        ),
        client(),
        ListDeadLetterSourceQueuesRequest::default(),
    );
    let queue_urls = result
        .get_queue_urls(false)
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(
        queue_urls[0],
        "https://sqs.us-east-1.amazonaws.com/123456789012/MySourceQueue"
    );
}
