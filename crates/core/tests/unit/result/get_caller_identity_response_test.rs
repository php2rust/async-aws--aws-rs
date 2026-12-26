//! Upstream: async-aws/core tests/Unit/Result/GetCallerIdentityResponseTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_core::sts::GetCallerIdentityResponse;

use crate::support::response;

#[test]
fn testGetCallerIdentityResponse() {
    // See https://docs.aws.amazon.com/STS/latest/APIReference/API_GetCallerIdentity.html
    let response = response(
        r#"<?xml version="1.0" encoding="UTF-8"?>
            <GetCallerIdentityResponse xmlns="https://sts.amazonaws.com/doc/2011-06-15/">
                <GetCallerIdentityResult>
                    <Arn>arn:aws:sts::123456789012:assumed-role/my-role-name/my-role-session-name</Arn>
                    <UserId>ARO123EXAMPLE123:my-role-session-name</UserId>
                    <Account>123456789012</Account>
                </GetCallerIdentityResult>
                <ResponseMetadata>
                    <RequestId>01234567-89ab-cdef-0123-456789abcdef</RequestId>
                </ResponseMetadata>
            </GetCallerIdentityResponse>
        "#,
        200,
    );
    let result = GetCallerIdentityResponse::from_response(response);
    assert!(
        result
            .get_user_id()
            .unwrap()
            .unwrap()
            .contains("ARO123EXAMPLE123:my-role-session-name")
    );
    assert!(
        result
            .get_account()
            .unwrap()
            .unwrap()
            .contains("123456789012")
    );
    assert!(
        result
            .get_arn()
            .unwrap()
            .unwrap()
            .contains("arn:aws:sts::123456789012:assumed-role/my-role-name/my-role-session-name")
    );
}
