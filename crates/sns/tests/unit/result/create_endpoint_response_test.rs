//! Upstream: async-aws/sns tests/Unit/Result/CreateEndpointResponseTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_sns::result::CreateEndpointResponse;

use crate::support::response;

#[test]
fn testCreateEndpointResponse() {
    let result = CreateEndpointResponse::from_response(response(
        r#"<CreatePlatformEndpointResponse xmlns="https://sns.amazonaws.com/doc/2010-03-31/">
    <CreatePlatformEndpointResult>
        <EndpointArn>arn:aws:sns:us-west-2:123456789012:endpoint/GCM/gcmpushapp/5e3e9847-3183-3f18-a7e8-671c3a57d4b3</EndpointArn>
    </CreatePlatformEndpointResult>
    <ResponseMetadata>
        <RequestId>6613341d-3e15-53f7-bf3c-7e56994ba278</RequestId>
    </ResponseMetadata>
</CreatePlatformEndpointResponse>"#,
    ));

    assert_eq!(
        result.get_endpoint_arn().unwrap().as_deref(),
        Some(
            "arn:aws:sns:us-west-2:123456789012:endpoint/GCM/gcmpushapp/5e3e9847-3183-3f18-a7e8-671c3a57d4b3"
        )
    );
}
