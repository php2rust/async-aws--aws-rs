//! Upstream: async-aws/dynamo-db tests/Unit/Result/UpdateTableOutputTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_dynamo_db::result::UpdateTableOutput;

use crate::support::response;

#[test]
#[expect(clippy::too_many_lines, reason = "one long request or response")]
fn testUpdateTableOutput() {
    let result = UpdateTableOutput::from_response(response(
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
                    "LastIncreaseDateTime": "1421874759.194",
                    "NumberOfDecreasesToday": 1,
                    "ReadCapacityUnits": 1,
                    "WriteCapacityUnits": 1
                },
                "TableName": "MusicCollection",
                "TableSizeBytes": 0,
                "TableStatus": "UPDATING"
            }
        }"#,
    ));

    assert_eq!(
        result
            .get_table_description()
            .unwrap()
            .unwrap()
            .get_attribute_definitions()[0]
            .get_attribute_name(),
        "Artist"
    );
    assert_eq!(
        result
            .get_table_description()
            .unwrap()
            .unwrap()
            .get_attribute_definitions()[1]
            .get_attribute_name(),
        "SongTitle"
    );
    assert_eq!(
        result
            .get_table_description()
            .unwrap()
            .unwrap()
            .get_creation_date_time()
            .unwrap()
            .format("Y-m-d H:i:s"),
        "2015-01-21 19:02:32"
    );
    assert_eq!(
        result
            .get_table_description()
            .unwrap()
            .unwrap()
            .get_creation_date_time()
            .unwrap()
            .format("u"),
        "062000"
    );
    assert_eq!(
        result
            .get_table_description()
            .unwrap()
            .unwrap()
            .get_key_schema()[0]
            .get_attribute_name(),
        "Artist"
    );
    assert_eq!(
        result
            .get_table_description()
            .unwrap()
            .unwrap()
            .get_key_schema()[0]
            .get_key_type(),
        "HASH"
    );
    assert_eq!(
        result
            .get_table_description()
            .unwrap()
            .unwrap()
            .get_table_name(),
        Some("MusicCollection")
    );
}
