//! Upstream: async-aws/sns tests/Unit/Input/PublishInputTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_sns::input::PublishInput;
use php2rs_async_aws_sns::value_object::MessageAttributeValue;

#[test]
fn testRequest() {
    let input = PublishInput {
        topic_arn: Some("arn:aws:sns:us-east-1:46563727:async".to_owned()),
        message: Some("Foo".to_owned()),
        subject: Some("MySubject".to_owned()),
        message_attributes: Some(vec![(
            "myAttribute".to_owned(),
            MessageAttributeValue {
                data_type: "String".to_owned(),
                string_value: Some("Foobar".to_owned()),
                binary_value: None,
            },
        )]),
        ..PublishInput::default()
    };

    let expected = "
        POST / HTTP/1.0
        Content-Type: application/x-www-form-urlencoded

        Action=Publish
        &Version=2010-03-31
        &TopicArn=arn%3Aaws%3Asns%3Aus-east-1%3A46563727%3Aasync
        &Message=Foo
        &Subject=MySubject
        &MessageAttributes.entry.1.Name=myAttribute
        &MessageAttributes.entry.1.Value.DataType=String
        &MessageAttributes.entry.1.Value.StringValue=Foobar
    ";

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
