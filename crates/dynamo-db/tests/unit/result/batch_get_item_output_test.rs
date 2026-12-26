//! Upstream: async-aws/dynamo-db tests/Unit/Result/BatchGetItemOutputTest.php

use php2rs_async_aws_dynamo_db::input::BatchGetItemInput;
use php2rs_async_aws_dynamo_db::result::BatchGetItemOutput;

use crate::support::{client, entry, response};

#[test]
fn testBatchGetItemOutput() {
    let result = BatchGetItemOutput::new(
        response(
            r#"{
    "Responses": {
        "Forum": [
            {
                "Name":{
                    "S":"Amazon DynamoDB"
                },
                "Threads":{
                    "N":"5"
                },
                "Messages":{
                    "N":"19"
                },
                "Views":{
                    "N":"35"
                }
            },
            {
                "Name":{
                    "S":"Amazon RDS"
                },
                "Threads":{
                    "N":"8"
                },
                "Messages":{
                    "N":"32"
                },
                "Views":{
                    "N":"38"
                }
            },
            {
                "Name":{
                    "S":"Amazon Redshift"
                },
                "Threads":{
                    "N":"12"
                },
                "Messages":{
                    "N":"55"
                },
                "Views":{
                    "N":"47"
                }
            }
        ],
        "Thread": [
            {
                "Tags":{
                    "SS":["Reads","MultipleUsers"]
                },
                "Message":{
                    "S":"How many users can read a single data item at a time? Are there any limits?"
                }
            }
        ]
    },
    "UnprocessedKeys": {
    },
    "ConsumedCapacity": [
        {
            "TableName": "Forum",
            "CapacityUnits": 3
        },
        {
            "TableName": "Thread",
            "CapacityUnits": 1
        }
    ]
}"#,
        ),
        client(),
        BatchGetItemInput::default(),
    );
    assert_eq!(
        result.get_unprocessed_keys().unwrap(),
        [] as [(
            std::string::String,
            php2rs_async_aws_dynamo_db::value_object::KeysAndAttributes
        ); 0]
    );
    let responses = result.get_responses().unwrap();
    assert!(responses.iter().any(|(name, _)| name == "Forum"));
    assert!(responses.iter().any(|(name, _)| name == "Thread"));
    assert_eq!(
        entry(&entry(&responses, "Forum")[0], "Name").get_s(),
        Some("Amazon DynamoDB")
    );
}
