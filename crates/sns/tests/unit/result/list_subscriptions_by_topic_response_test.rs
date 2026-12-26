//! Upstream: async-aws/sns tests/Unit/Result/ListSubscriptionsByTopicResponseTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_sns::result::ListSubscriptionsByTopicResponse;

use crate::support::response;

#[test]
fn testListSubscriptionsByTopicResponse() {
    let result = ListSubscriptionsByTopicResponse::from_response(response(
        r#"<ListSubscriptionsByTopicResponse xmlns="https://sns.amazonaws.com/doc/2010-03-31/">
    <ListSubscriptionsByTopicResult>
        <Subscriptions>
            <member>
                <TopicArn>arn:aws:sns:us-east-2:123456789012:My-Topic</TopicArn>
                <Protocol>email</Protocol>
                <SubscriptionArn>arn:aws:sns:us-east-2:123456789012:My-Topic:80289ba6-0fd4-4079-afb4-ce8c8260f0ca</SubscriptionArn>
                <Owner>123456789012</Owner>
                <Endpoint>example@amazon.com</Endpoint>
            </member>
        </Subscriptions>
    </ListSubscriptionsByTopicResult>
    <ResponseMetadata>
        <RequestId>b9275252-3774-11df-9540-99d0768312d3</RequestId>
    </ResponseMetadata>
</ListSubscriptionsByTopicResponse>"#,
    ));

    let subscription = &result
        .get_subscriptions(true)
        .collect::<Result<Vec<_>, _>>()
        .unwrap()[0];
    assert_eq!(
        subscription.get_topic_arn(),
        Some("arn:aws:sns:us-east-2:123456789012:My-Topic")
    );
    assert_eq!(subscription.get_protocol(), Some("email"));
    assert_eq!(
        subscription.get_subscription_arn(),
        Some("arn:aws:sns:us-east-2:123456789012:My-Topic:80289ba6-0fd4-4079-afb4-ce8c8260f0ca")
    );
    assert_eq!(subscription.get_owner(), Some("123456789012"));
    assert_eq!(subscription.get_endpoint(), Some("example@amazon.com"));
}
