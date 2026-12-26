//! Upstream: async-aws/dynamo-db tests/Unit/Result/ScanOutputTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_dynamo_db::result::ScanOutput;

use crate::support::{entry, response};

#[test]
fn testScanOutput() {
    let result = ScanOutput::from_response(response(
        r#"{
            "ConsumedCapacity": [],
            "Count": 2,
            "Items": [
                {
                    "AlbumTitle": {
                        "S": "Somewhat Famous"
                    },
                    "SongTitle": {
                        "S": "Call Me Today"
                    }
                },
                {
                    "AlbumTitle": {
                        "S": "Blue Sky Blues"
                    },
                    "SongTitle": {
                        "S": "Scared of My Shadow"
                    }
                }
            ],
            "ScannedCount": 3
        }"#,
    ));

    let items = result
        .get_items(true)
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(items[0].len(), 2);
    assert!(items[0].iter().any(|(name, _)| name == "AlbumTitle"));
    assert_eq!(
        entry(&items[0], "AlbumTitle").get_s(),
        Some("Somewhat Famous")
    );
    assert!(items[0].iter().any(|(name, _)| name == "SongTitle"));
    assert_eq!(entry(&items[0], "SongTitle").get_s(), Some("Call Me Today"));
    assert_eq!(items.len(), 2);
    assert_eq!(result.get_count().unwrap(), Some(2));
    assert_eq!(result.get_scanned_count().unwrap(), Some(3));
}
