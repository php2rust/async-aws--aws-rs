//! Upstream: async-aws/dynamo-db tests/Unit/Input/BatchWriteItemInputTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_dynamo_db::input::BatchWriteItemInput;
use php2rs_async_aws_dynamo_db::value_object::{AttributeValue, PutRequest, WriteRequest};

#[test]
#[expect(clippy::too_many_lines, reason = "one long request or response")]
fn testRequest() {
    let input = BatchWriteItemInput {
        request_items: Some(vec![(
            "Forum".to_owned(),
            vec![
                WriteRequest {
                    put_request: Some(PutRequest {
                        item: vec![
                            ("Name".to_owned(), AttributeValue::string("Amazon DynamoDB")),
                            (
                                "Category".to_owned(),
                                AttributeValue::string("Amazon Web Services"),
                            ),
                        ],
                    }),
                    ..WriteRequest::default()
                },
                WriteRequest {
                    put_request: Some(PutRequest {
                        item: vec![
                            ("Name".to_owned(), AttributeValue::string("Amazon RDS")),
                            (
                                "Category".to_owned(),
                                AttributeValue::string("Amazon Web Services"),
                            ),
                        ],
                    }),
                    ..WriteRequest::default()
                },
                WriteRequest {
                    put_request: Some(PutRequest {
                        item: vec![
                            ("Name".to_owned(), AttributeValue::string("Amazon Redshift")),
                            (
                                "Category".to_owned(),
                                AttributeValue::string("Amazon Web Services"),
                            ),
                        ],
                    }),
                    ..WriteRequest::default()
                },
                WriteRequest {
                    put_request: Some(PutRequest {
                        item: vec![
                            (
                                "Name".to_owned(),
                                AttributeValue::string("Amazon ElastiCache"),
                            ),
                            (
                                "Category".to_owned(),
                                AttributeValue::string("Amazon Web Services"),
                            ),
                        ],
                    }),
                    ..WriteRequest::default()
                },
            ],
        )]),
        return_consumed_capacity: Some("TOTAL".to_owned()),
        ..BatchWriteItemInput::default()
    };
    let expected = r#"
    POST / HTTP/1.0
    Content-Type: application/x-amz-json-1.0
    X-Amz-Target: DynamoDB_20120810.BatchWriteItem
    Accept: application/json

{
    "RequestItems": {
        "Forum": [
            {
                "PutRequest": {
                    "Item": {
                        "Name": {
                            "S": "Amazon DynamoDB"
                        },
                        "Category": {
                            "S": "Amazon Web Services"
                        }
                    }
                }
            },
            {
                "PutRequest": {
                    "Item": {
                        "Name": {
                            "S": "Amazon RDS"
                        },
                        "Category": {
                            "S": "Amazon Web Services"
                        }
                    }
                }
            },
            {
                "PutRequest": {
                    "Item": {
                        "Name": {
                            "S": "Amazon Redshift"
                        },
                        "Category": {
                            "S": "Amazon Web Services"
                        }
                    }
                }
            },
            {
                "PutRequest": {
                    "Item": {
                        "Name": {
                            "S": "Amazon ElastiCache"
                        },
                        "Category": {
                            "S": "Amazon Web Services"
                        }
                    }
                }
            }
        ]
    },
    "ReturnConsumedCapacity": "TOTAL"
}
        "#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
