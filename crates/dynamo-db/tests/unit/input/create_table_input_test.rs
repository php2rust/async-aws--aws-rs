//! Upstream: async-aws/dynamo-db tests/Unit/Input/CreateTableInputTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_dynamo_db::input::CreateTableInput;
use php2rs_async_aws_dynamo_db::value_object::{
    AttributeDefinition, KeySchemaElement, LocalSecondaryIndex, Projection, ProvisionedThroughput,
    Tag,
};

#[test]
fn testRequest() {
    let input = CreateTableInput {
        attribute_definitions: Some(vec![AttributeDefinition::new("ForumName", "S")]),
        table_name: Some("Thread".to_owned()),
        key_schema: Some(vec![KeySchemaElement::new("ForumName", "HASH")]),
        local_secondary_indexes: Some(vec![LocalSecondaryIndex {
            index_name: "LastPostIndex".to_owned(),
            key_schema: vec![KeySchemaElement::new("ForumName", "HASH")],
            projection: Projection {
                projection_type: Some("KEYS_ONLY".to_owned()),
                ..Projection::default()
            },
        }]),
        billing_mode: Some("PROVISIONED".to_owned()),
        provisioned_throughput: Some(ProvisionedThroughput {
            read_capacity_units: 1337,
            write_capacity_units: 1337,
        }),
        tags: Some(vec![Tag {
            key: "Owner".to_owned(),
            value: "BlueTeam".to_owned(),
        }]),
        ..CreateTableInput::default()
    };
    // see example-1.json from SDK
    let expected = r#"
POST / HTTP/1.0
Content-Type: application/x-amz-json-1.0
x-amz-target: DynamoDB_20120810.CreateTable
Accept: application/json

{
    "AttributeDefinitions": [
        {
            "AttributeName": "ForumName",
            "AttributeType": "S"
        }
    ],
    "TableName": "Thread",
    "KeySchema": [
        {
            "AttributeName": "ForumName",
            "KeyType": "HASH"
        }
    ],
    "LocalSecondaryIndexes": [
        {
            "IndexName": "LastPostIndex",
            "KeySchema": [
                {
                    "AttributeName": "ForumName",
                    "KeyType": "HASH"
                }
            ],
            "Projection": {
                "ProjectionType": "KEYS_ONLY"
            }
        }
    ],
    "BillingMode": "PROVISIONED",
    "ProvisionedThroughput": {
        "ReadCapacityUnits": 1337,
        "WriteCapacityUnits": 1337
    },
    "Tags": [
      {
         "Key": "Owner",
         "Value": "BlueTeam"
      }
   ]
}
"#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
