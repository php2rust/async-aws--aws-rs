//! Upstream: async-aws/core tests/Unit/Result/AssumeRoleResponseTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_core::sts::AssumeRoleResponse;

use crate::support::response;

#[test]
fn testAssumeRoleResponse() {
    let response = response(
        r#"<?xml version="1.0" encoding="UTF-8"?>
            <AssumeRoleResponse xmlns="https://sts.amazonaws.com/doc/2011-06-15/">
                <AssumeRoleResult>
                    <AssumedRoleUser>
                        <Arn>arn:aws:sts::123456789012:assumed-role/demo/TestAR</Arn>
                        <AssumedRoleId>ARO123EXAMPLE123:TestAR</AssumedRoleId>
                    </AssumedRoleUser>
                    <Credentials>
                        <AccessKeyId>ASIAIOSFODNN7EXAMPLE</AccessKeyId>
                        <SecretAccessKey>wJalrXUtnFEMI/K7MDENG/bPxRfiCYzEXAMPLEKEY</SecretAccessKey>
                        <SessionToken>
                            AQoDYXdzEPT//////////wEXAMPLEtc764bNrC9SAPBSM22wDOk4x4HIZ8j4FZTwdQW
                            LWsKWHGBuFqwAeMicRXmxfpSPfIeoIYRqTflfKD8YUuwthAx7mSEI/qkPpKPi/kMcGd
                            QrmGdeehM4IC1NtBmUpp2wUE8phUZampKsburEDy0KPkyQDYwT7WZ0wq5VSXDvp75YU
                            9HFvlRd8Tx6q6fE8YQcHNVXAkiY9q6d+xo0rKwT38xVqr7ZD0u0iPPkUL64lIZbqBAz
                            +scqKmlzm8FDrypNC9Yjc8fPOLn9FX9KSYvKTr4rvx3iSIlTJabIQwj2ICCR/oLxBA==
                        </SessionToken>
                        <Expiration>2019-11-09T13:34:41Z</Expiration>
                    </Credentials>
                    <PackedPolicySize>6</PackedPolicySize>
                </AssumeRoleResult>
                <ResponseMetadata>
                    <RequestId>c6104cbe-af31-11e0-8154-cbc7ccf896c7</RequestId>
                </ResponseMetadata>
            </AssumeRoleResponse>
        "#,
        200,
    );
    let result = AssumeRoleResponse::from_response(response);
    let user = result.get_assumed_role_user().unwrap().unwrap();
    assert_eq!(
        "arn:aws:sts::123456789012:assumed-role/demo/TestAR",
        user.arn
    );
    assert_eq!("ARO123EXAMPLE123:TestAR", user.assumed_role_id);
    let credentials = result.get_credentials().unwrap().unwrap();
    assert_eq!("ASIAIOSFODNN7EXAMPLE", credentials.get_access_key_id());
    assert_eq!(
        "wJalrXUtnFEMI/K7MDENG/bPxRfiCYzEXAMPLEKEY",
        credentials.get_secret_access_key()
    );
    assert!(credentials.get_session_token().contains("AQoDYXdzEPT"));
    assert_eq!("20191109", credentials.get_expiration().format("Ymd"));
    assert_eq!(Some(6), result.get_packed_policy_size().unwrap());
}
