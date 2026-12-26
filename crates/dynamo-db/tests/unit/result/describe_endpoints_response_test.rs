//! Upstream: async-aws/dynamo-db tests/Unit/Result/DescribeEndpointsResponseTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_dynamo_db::result::DescribeEndpointsResponse;

use crate::support::response;

#[test]
fn testDescribeEndpointsResponse() {
    let result = DescribeEndpointsResponse::from_response(response(
        r#"{
           "Endpoints": [
              {
                 "Address": "www.aws.com",
                 "CachePeriodInMinutes": 1234
              }
           ]
        }"#,
    ));

    assert_eq!(result.get_endpoints().unwrap().len(), 1);

    assert_eq!(
        result.get_endpoints().unwrap()[0].get_address(),
        "www.aws.com"
    );
    assert_eq!(
        result.get_endpoints().unwrap()[0].get_cache_period_in_minutes(),
        1234
    );
}
