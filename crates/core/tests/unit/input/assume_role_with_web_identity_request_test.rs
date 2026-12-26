//! Upstream: async-aws/core tests/Unit/Input/AssumeRoleWithWebIdentityRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::sts::{AssumeRoleWithWebIdentityRequest, PolicyDescriptorType};
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;

#[test]
fn testRequest() {
    let input = AssumeRoleWithWebIdentityRequest {
        role_arn: Some("arn:aws:iam::123456789012:role/FederatedWebIdentityRole".to_owned()),
        role_session_name: Some("app1".to_owned()),
        web_identity_token: Some("FooBarBaz".to_owned()),
        provider_id: Some("www.amazon.com".to_owned()),
        policy_arns: Some(vec![
            PolicyDescriptorType {
                arn: Some("arn:aws:iam::123456789012:policy/q=webidentitydemopolicy1".to_owned()),
            },
            PolicyDescriptorType {
                arn: Some("arn:aws:iam::123456789012:policy/webidentitydemopolicy2".to_owned()),
            },
        ]),
        duration_seconds: Some(3600),
        ..AssumeRoleWithWebIdentityRequest::default()
    };

    // See https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRoleWithWebIdentity.html
    let expected = "
            POST / HTTP/1.0
            Content-Type: application/x-www-form-urlencoded

            Action=AssumeRoleWithWebIdentity
            &Version=2011-06-15
            &DurationSeconds=3600
            &PolicyArns.member.1.arn=arn%3Aaws%3Aiam%3A%3A123456789012%3Apolicy%2Fq%3Dwebidentitydemopolicy1
            &PolicyArns.member.2.arn=arn%3Aaws%3Aiam%3A%3A123456789012%3Apolicy%2Fwebidentitydemopolicy2
            &ProviderId=www.amazon.com
            &RoleSessionName=app1
            &RoleArn=arn%3Aaws%3Aiam%3A%3A123456789012%3Arole%2FFederatedWebIdentityRole
            &WebIdentityToken=FooBarBaz
        ";
    assert_request_equals_http_request(expected, &input.request().unwrap());
}
