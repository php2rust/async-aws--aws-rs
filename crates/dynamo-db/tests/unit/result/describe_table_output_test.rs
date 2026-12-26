//! Upstream: async-aws/dynamo-db tests/Unit/Result/DescribeTableOutputTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_dynamo_db::result::DescribeTableOutput;

use crate::support::response;

#[test]
fn testDescribeTableOutput() {
    // see example-1.json from SDK
    let result = DescribeTableOutput::from_response(response(
        r#"{
            "Table": {
                "AttributeDefinitions": [
                    {
                        "AttributeName": "Artist",
                        "AttributeType": "S"
                    },
                    {
                        "AttributeName": "SongTitle",
                        "AttributeType": "S"
                    }
                ],
                "CreationDateTime": "1421866952.062",
                "ItemCount": 0,
                "KeySchema": [
                    {
                        "AttributeName": "Artist",
                        "KeyType": "HASH"
                    },
                    {
                        "AttributeName": "SongTitle",
                        "KeyType": "RANGE"
                    }
                ],
                "ProvisionedThroughput": {
                    "NumberOfDecreasesToday": 1,
                    "ReadCapacityUnits": 5,
                    "WriteCapacityUnits": 5
                },
                "TableName": "Music",
                "TableSizeBytes": 0,
                "TableStatus": "ACTIVE"
            }
        }"#,
    ));

    let table = result.get_table().unwrap().unwrap();
    let definitions = table.get_attribute_definitions();
    assert_eq!(definitions[0].get_attribute_name(), "Artist");
    assert_eq!(definitions[1].get_attribute_name(), "SongTitle");
    assert_eq!(definitions[1].get_attribute_type(), "S");
    assert_eq!(table.get_table_name(), Some("Music"));
}
