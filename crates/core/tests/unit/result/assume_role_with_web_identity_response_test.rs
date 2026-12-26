//! Upstream: async-aws/core tests/Unit/Result/AssumeRoleWithWebIdentityResponseTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_core::sts::AssumeRoleWithWebIdentityResponse;
use php2rs_compatibility_tools::date::DateTimeImmutable;

use crate::support::response;

#[test]
fn testAssumeRoleWithWebIdentityResponse() {
    // See https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRoleWithWebIdentity.html
    let response = response(
        r#"<AssumeRoleWithWebIdentityResponse xmlns="https://sts.amazonaws.com/doc/2011-06-15/">
            <AssumeRoleWithWebIdentityResult>
                <SubjectFromWebIdentityToken>amzn1.account.AF6RHO7KZU5XRVQJGXK6HB56KR2A</SubjectFromWebIdentityToken>
                <Audience>client.5498841531868486423.1548@apps.example.com</Audience>
                <AssumedRoleUser>
                    <Arn>arn:aws:sts::123456789012:assumed-role/FederatedWebIdentityRole/app1</Arn>
                    <AssumedRoleId>AROACLKWSDQRAOEXAMPLE:app1</AssumedRoleId>
                </AssumedRoleUser>
                <Credentials>
                    <SessionToken>AQoDYXdzEE0a8ANXXXXXXXXNO1ewxE5TijQyp+IEXAMPLE</SessionToken>
                    <SecretAccessKey>wJalrXUtnFEMI/K7MDENG/bPxRfiCYzEXAMPLEKEY</SecretAccessKey>
                    <Expiration>2014-10-24T23:00:23Z</Expiration>
                    <AccessKeyId>ASgeIAIOSFODNN7EXAMPLE</AccessKeyId>
                </Credentials>
                <Provider>www.amazon.com</Provider>
            </AssumeRoleWithWebIdentityResult>
            <ResponseMetadata>
                <RequestId>ad4156e9-bce1-11e2-82e6-6b6efEXAMPLE</RequestId>
            </ResponseMetadata>
        </AssumeRoleWithWebIdentityResponse>"#,
        200,
    );
    let result = AssumeRoleWithWebIdentityResponse::from_response(response);
    assert_eq!(
        Some("amzn1.account.AF6RHO7KZU5XRVQJGXK6HB56KR2A".to_owned()),
        result.get_subject_from_web_identity_token().unwrap()
    );
    let user = result.get_assumed_role_user().unwrap().unwrap();
    assert_eq!(
        "arn:aws:sts::123456789012:assumed-role/FederatedWebIdentityRole/app1",
        user.arn
    );
    assert_eq!("AROACLKWSDQRAOEXAMPLE:app1", user.assumed_role_id);
    let credentials = result.get_credentials().unwrap().unwrap();
    assert_eq!(
        "AQoDYXdzEE0a8ANXXXXXXXXNO1ewxE5TijQyp+IEXAMPLE",
        credentials.get_session_token()
    );
    assert_eq!(
        "wJalrXUtnFEMI/K7MDENG/bPxRfiCYzEXAMPLEKEY",
        credentials.get_secret_access_key()
    );
    assert_eq!(
        &DateTimeImmutable::new("2014-10-24T23:00:23Z", None).unwrap(),
        credentials.get_expiration()
    );
    assert_eq!("ASgeIAIOSFODNN7EXAMPLE", credentials.get_access_key_id());
    assert_eq!(
        Some("www.amazon.com".to_owned()),
        result.get_provider().unwrap()
    );
    assert_eq!(
        Some("client.5498841531868486423.1548@apps.example.com".to_owned()),
        result.get_audience().unwrap()
    );
}
