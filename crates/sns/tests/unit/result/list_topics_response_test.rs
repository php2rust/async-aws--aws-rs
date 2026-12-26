//! Upstream: async-aws/sns tests/Unit/Result/ListTopicsResponseTest.php

use php2rs_async_aws_sns::input::ListTopicsInput;
use php2rs_async_aws_sns::result::ListTopicsResponse;
use php2rs_async_aws_sns::value_object::Topic;

use crate::support::{client, response};

#[test]
fn testListTopicsResponse() {
    let result = ListTopicsResponse::new(
        response(
            r#"<ListTopicsResponse xmlns="http://sns.amazonaws.com/doc/2010-03-31/">
  <ListTopicsResult>
    <Topics>
      <member>
        <TopicArn>arn:aws:sns:eu-west-1:000000000000:MyTopic1</TopicArn>
      </member>
      <member>
        <TopicArn>arn:aws:sns:eu-west-1:000000000000:MyTopic2</TopicArn>
      </member>
    </Topics>
  </ListTopicsResult>
</ListTopicsResponse>"#,
        ),
        client(),
        ListTopicsInput::default(),
    );
    assert_eq!(
        result
            .get_topics(false)
            .collect::<Result<Vec<_>, _>>()
            .unwrap(),
        vec![
            Topic {
                topic_arn: Some("arn:aws:sns:eu-west-1:000000000000:MyTopic1".to_owned())
            },
            Topic {
                topic_arn: Some("arn:aws:sns:eu-west-1:000000000000:MyTopic2".to_owned())
            }
        ]
    );
}
