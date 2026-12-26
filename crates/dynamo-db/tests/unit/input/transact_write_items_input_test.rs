//! Upstream: async-aws/dynamo-db tests/Unit/Input/TransactWriteItemsInputTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_dynamo_db::input::TransactWriteItemsInput;
use php2rs_async_aws_dynamo_db::value_object::{AttributeValue, Put, TransactWriteItem};

#[test]
fn testRequest() {
    let input = TransactWriteItemsInput {
        transact_items: Some(vec![TransactWriteItem {
            put: Some(Put {
                table_name: "Thread".to_owned(),
                item: vec![
                    (
                        "ForumName".to_owned(),
                        AttributeValue::string("Amazon DynamoDB"),
                    ),
                    (
                        "Subject".to_owned(),
                        AttributeValue::string("How do I update multiple items?"),
                    ),
                    (
                        "Tags".to_owned(),
                        AttributeValue {
                            ss: Some(vec![
                                "Update".to_owned(),
                                "Multiple Items".to_owned(),
                                "HelpMe".to_owned(),
                            ]),
                            ..AttributeValue::default()
                        },
                    ),
                    (
                        "EmptyM".to_owned(),
                        AttributeValue {
                            m: Some(vec![]),
                            ..AttributeValue::default()
                        },
                    ),
                ],
                condition_expression: Some("ForumName <> :f and Subject <> :s".to_owned()),
                expression_attribute_values: Some(vec![
                    (":f".to_owned(), AttributeValue::string("Amazon DynamoDB")),
                    (
                        ":s".to_owned(),
                        AttributeValue::string("How do I update multiple items?"),
                    ),
                ]),
                ..Put::default()
            }),
            ..TransactWriteItem::default()
        }]),
        client_request_token: Some("aaaabbbbccccddddeeeeffff".to_owned()),
        ..TransactWriteItemsInput::default()
    };
    let expected = r#"
POST / HTTP/1.0
Content-Type: application/x-amz-json-1.0
x-amz-target: DynamoDB_20120810.TransactWriteItems
Accept: application/json

{
    "TransactItems": [
        {
            "Put": {
                "Item": {
                    "ForumName": {
                        "S": "Amazon DynamoDB"
                    },
                    "Subject": {
                        "S": "How do I update multiple items?"
                    },
                    "Tags": {
                        "SS": ["Update", "Multiple Items", "HelpMe"]
                    },
                    "EmptyM": {
                        "M": {}
                    }
                },
                "TableName": "Thread",
                "ConditionExpression": "ForumName <> :f and Subject <> :s",
                "ExpressionAttributeValues": {
                    ":f": {
                        "S": "Amazon DynamoDB"
                    },
                    ":s": {
                        "S": "How do I update multiple items?"
                    }
                }
            }
        }
    ],
    "ClientRequestToken": "aaaabbbbccccddddeeeeffff"
}
"#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
