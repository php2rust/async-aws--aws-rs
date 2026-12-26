//! Upstream: async-aws/sqs tests/Unit/Result/ListMessageMoveTasksResultTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_sqs::result::ListMessageMoveTasksResult;

use crate::support::response;

#[test]
fn testListMessageMoveTasksResult() {
    let result = ListMessageMoveTasksResult::from_response(response(
        r#"        {
          "Results": [
                {
                    "ApproximateNumberOfMessagesMoved": 50,
                    "ApproximateNumberOfMessagesToMove": 0,
                    "DestinationArn": "arn:aws:sqs:us-east-1:555555555555:MySourceQueue",
                    "MaxNumberOfMessagesPerSecond": 20,
                    "SourceArn": "arn:aws:sqs:us-east-1:555555555555:MyDeadLetterQueue",
                    "StartedTimestamp": 1684429053010,
                    "Status": "COMPLETED"
                }
            ]
        }"#,
    ));

    let entry = &result.get_results().unwrap()[0];
    assert_eq!(entry.get_approximate_number_of_messages_moved(), Some(50));
    assert_eq!(entry.get_approximate_number_of_messages_to_move(), Some(0));
    assert_eq!(
        entry.get_destination_arn(),
        Some("arn:aws:sqs:us-east-1:555555555555:MySourceQueue")
    );
    assert_eq!(entry.get_max_number_of_messages_per_second(), Some(20));
    assert_eq!(
        entry.get_source_arn(),
        Some("arn:aws:sqs:us-east-1:555555555555:MyDeadLetterQueue")
    );
    assert_eq!(entry.get_started_timestamp(), Some(1_684_429_053_010));
    assert_eq!(entry.get_status(), Some("COMPLETED"));
}
