//! Upstream: async-aws/dynamo-db tests/Unit/Result/GetItemOutputTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_dynamo_db::result::GetItemOutput;
use php2rs_async_aws_dynamo_db::value_object::attribute;

use crate::support::response;

#[test]
fn testGetItemOutput() {
    // see example-1.json from SDK
    let result = GetItemOutput::from_response(response(
        r#"{
            "Item": {
                "AlbumTitle": {
                    "S": "Songs About Life"
                },
                "Artist": {
                    "S": "Acme Band"
                },
                "SongTitle": {
                    "S": "Happy Day"
                }
            }
        }"#,
    ));

    let item = result.get_item().unwrap();
    let s = |name| attribute(&item, name).unwrap().get_s();
    assert_eq!(s("AlbumTitle"), Some("Songs About Life"));
    assert_eq!(s("Artist"), Some("Acme Band"));
    assert_eq!(s("SongTitle"), Some("Happy Day"));
}
