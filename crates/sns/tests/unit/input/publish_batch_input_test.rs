//! Upstream: async-aws/sns tests/Unit/Input/PublishBatchInputTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_sns::input::PublishBatchInput;
use php2rs_async_aws_sns::value_object::{MessageAttributeValue, PublishBatchRequestEntry};

#[test]
fn testRequest() {
    let input = PublishBatchInput {
        topic_arn: Some("arn:aws:sns:us-east-1:46563727:async".to_owned()),
        publish_batch_request_entries: Some(vec![PublishBatchRequestEntry {
            id: "qwertyuiop".to_owned(),
            message: "Foo".to_owned(),
            subject: Some("MySubject".to_owned()),
            message_attributes: Some(vec![(
                "myAttribute".to_owned(),
                MessageAttributeValue {
                    data_type: "String".to_owned(),
                    string_value: Some("Foobar".to_owned()),
                    ..MessageAttributeValue::default()
                },
            )]),
            ..PublishBatchRequestEntry::default()
        }]),
        ..PublishBatchInput::default()
    };
    let expected = r"
            POST / HTTP/1.0
            Content-Type: application/x-www-form-urlencoded

            Action=PublishBatch
            &PublishBatchRequestEntries.member.1.Id=qwertyuiop
            &PublishBatchRequestEntries.member.1.Message=Foo
            &PublishBatchRequestEntries.member.1.MessageAttributes.entry.1.Name=myAttribute
            &PublishBatchRequestEntries.member.1.MessageAttributes.entry.1.Value.DataType=String
            &PublishBatchRequestEntries.member.1.MessageAttributes.entry.1.Value.StringValue=Foobar
            &PublishBatchRequestEntries.member.1.Subject=MySubject
            &TopicArn=arn%3Aaws%3Asns%3Aus-east-1%3A46563727%3Aasync
            &Version=2010-03-31
                ";

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
