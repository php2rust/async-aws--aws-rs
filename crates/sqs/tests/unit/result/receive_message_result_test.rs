//! Upstream: async-aws/sqs tests/Unit/Result/ReceiveMessageResultTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_sqs::result::ReceiveMessageResult;

use crate::support::response;

#[test]
fn testReceiveMessageResult() {
    let result = ReceiveMessageResult::from_response(response(
        r#"{
    "Messages": [
        {
            "Attributes": {
                "SenderId": "195004372649",
                "ApproximateFirstReceiveTimestamp": "1250700979248",
                "ApproximateReceiveCount": "1",
                "SentTimestamp": "1677112427387"
            },
            "Body": "This is a test message",
            "MD5OfBody": "fafb00f5732ab283681e124bf8747ed1",
            "MessageId": "5fea7756-0ea4-451a-a703-a558b933e274",
            "ReceiptHandle": "AQEBaZ+j5qUoOAoxlmrCQPkBm9njMWXqemmIG6shMHCO6fV20JrQYg/AiZ8JELwLwOu5U61W+aIX5Qzu7GGofxJuvzymr4Ph53RiR0mudj4InLSgpSspYeTRDteBye5tV/txbZDdNZxsi+qqZA9xPnmMscKQqF6pGhnGIKrnkYGl45Nl6GPIZv62LrIRb6mSqOn1fn0yqrvmWuuY3w2UzQbaYunJWGxpzZze21EOBtywknU3Je/g7G9is+c6K9hGniddzhLkK1tHzZKjejOU4jokaiB4nmi0dF3JqLzDsQuPF0Gi8qffhEvw56nl8QCbluSJScFhJYvoagGnDbwOnd9z50L239qtFIgETdpKyirlWwl/NGjWJ45dqWpiW3d2Ws7q"
        }
    ]
}"#,
    ));

    let messages = result.get_messages().unwrap();
    assert_eq!(messages.len(), 1);
    let message = &messages[0];
    assert_eq!(
        message.get_message_id(),
        Some("5fea7756-0ea4-451a-a703-a558b933e274")
    );
    assert_eq!(
        message.get_md5_of_body(),
        Some("fafb00f5732ab283681e124bf8747ed1")
    );
    assert_eq!(message.get_attribute("SenderId"), Some("195004372649"));
    assert_eq!(
        message.get_attribute("ApproximateFirstReceiveTimestamp"),
        Some("1250700979248")
    );
}
