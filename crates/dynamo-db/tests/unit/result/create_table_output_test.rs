//! Upstream: async-aws/dynamo-db tests/Unit/Result/CreateTableOutputTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_dynamo_db::result::CreateTableOutput;

use crate::support::response;

#[test]
fn testCreateTableOutput() {
    // see example-1.json from SDK
    let result = CreateTableOutput::from_response(response(
        r#"{
            "TableDescription": {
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
                "CreationDateTime": 1.36372808007E9,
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
                    "ReadCapacityUnits": 5,
                    "WriteCapacityUnits": 5
                },
                "TableName": "Music",
                "TableSizeBytes": 0,
                "TableStatus": "CREATING"
            }
        }"#,
    ));

    let table = result.get_table_description().unwrap().unwrap();
    assert_eq!(
        table.get_attribute_definitions()[0].get_attribute_name(),
        "Artist"
    );
    assert_eq!(
        table.get_attribute_definitions()[1].get_attribute_name(),
        "SongTitle"
    );
    let created = table.get_creation_date_time().unwrap();
    assert_eq!(created.format("Y-m-d H:i:s"), "2013-03-19 21:21:20");
    assert_eq!(created.format("u"), "070000");
    assert_eq!(table.get_key_schema()[0].get_attribute_name(), "Artist");
    assert_eq!(table.get_key_schema()[0].get_key_type(), "HASH");
    assert_eq!(table.get_table_name(), Some("Music"));
}
