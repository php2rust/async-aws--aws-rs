//! Upstream: async-aws/dynamo-db tests/Unit/Input/BatchGetItemInputTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_dynamo_db::input::BatchGetItemInput;
use php2rs_async_aws_dynamo_db::value_object::{AttributeValue, KeysAndAttributes};

#[test]
fn testRequest() {
    let input = BatchGetItemInput {
        request_items: Some(vec![
            (
                "Forum".to_owned(),
                KeysAndAttributes {
                    keys: vec![
                        vec![("Name".to_owned(), AttributeValue::string("Amazon DynamoDB"))],
                        vec![("Name".to_owned(), AttributeValue::string("Amazon RDS"))],
                        vec![("Name".to_owned(), AttributeValue::string("Amazon Redshift"))],
                    ],
                    projection_expression: Some("Name, Threads, Messages, Views".to_owned()),
                    ..KeysAndAttributes::default()
                },
            ),
            (
                "Thread".to_owned(),
                KeysAndAttributes {
                    keys: vec![vec![
                        (
                            "ForumName".to_owned(),
                            AttributeValue::string("Amazon DynamoDB"),
                        ),
                        (
                            "Subject".to_owned(),
                            AttributeValue::string("Concurrent reads"),
                        ),
                    ]],
                    projection_expression: Some("Tags, Message".to_owned()),
                    ..KeysAndAttributes::default()
                },
            ),
        ]),
        return_consumed_capacity: Some("TOTAL".to_owned()),
        ..BatchGetItemInput::default()
    };
    let expected = r#"
    POST / HTTP/1.0
    Content-Type: application/x-amz-json-1.0
    x-amz-target: DynamoDB_20120810.BatchGetItem
    Accept: application/json

{
    "RequestItems": {
        "Forum": {
            "Keys": [
                {
                    "Name":{"S":"Amazon DynamoDB"}
                },
                {
                    "Name":{"S":"Amazon RDS"}
                },
                {
                    "Name":{"S":"Amazon Redshift"}
                }
            ],
            "ProjectionExpression":"Name, Threads, Messages, Views"
        },
        "Thread": {
            "Keys": [
                {
                    "ForumName":{"S":"Amazon DynamoDB"},
                    "Subject":{"S":"Concurrent reads"}
                }
            ],
            "ProjectionExpression":"Tags, Message"
        }
    },
    "ReturnConsumedCapacity": "TOTAL"
}
        "#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
