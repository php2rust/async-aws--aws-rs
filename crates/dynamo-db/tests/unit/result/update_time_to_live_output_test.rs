//! Upstream: async-aws/dynamo-db tests/Unit/Result/UpdateTimeToLiveOutputTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_dynamo_db::result::UpdateTimeToLiveOutput;

use crate::support::response;

#[test]
fn testUpdateTimeToLiveOutput() {
    let result = UpdateTimeToLiveOutput::from_response(response(
        r#"{
           "TimeToLiveSpecification": {
              "AttributeName": "attribute",
              "Enabled": true
           }
        }"#,
    ));

    assert_eq!(
        result
            .get_time_to_live_specification()
            .unwrap()
            .unwrap()
            .get_attribute_name(),
        "attribute"
    );
    assert!(
        result
            .get_time_to_live_specification()
            .unwrap()
            .unwrap()
            .get_enabled()
    );
}
