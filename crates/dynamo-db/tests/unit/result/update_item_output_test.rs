//! Upstream: async-aws/dynamo-db tests/Unit/Result/UpdateItemOutputTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_dynamo_db::result::UpdateItemOutput;

use crate::support::{entry, response};

#[test]
fn testUpdateItemOutput() {
    let result = UpdateItemOutput::from_response(response(
        r#"{
            "Attributes": {
                "AlbumTitle": {
                    "S": "Louder Than Ever"
                },
                "Artist": {
                    "S": "Acme Band"
                },
                "SongTitle": {
                    "S": "Happy Day"
                },
                "Year": {
                    "N": "2015"
                }
            }
        }"#,
    ));

    let attributes = result.get_attributes().unwrap();
    assert_eq!(attributes.len(), 4);
    assert!(attributes.iter().any(|(name, _)| name == "AlbumTitle"));
    assert_eq!(
        entry(&attributes, "AlbumTitle").get_s(),
        Some("Louder Than Ever")
    );
    assert!(attributes.iter().any(|(name, _)| name == "SongTitle"));
    assert_eq!(entry(&attributes, "SongTitle").get_s(), Some("Happy Day"));
    assert!(attributes.iter().any(|(name, _)| name == "Year"));
    assert_eq!(entry(&attributes, "Year").get_n(), Some("2015"));
    assert!(entry(&attributes, "Year").get_s().is_none());
}
