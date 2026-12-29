//! Upstream: async-aws/sso tests/Unit/Input/GetRoleCredentialsRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_sso::input::GetRoleCredentialsRequest;

#[test]
fn testRequest() {
    let input = GetRoleCredentialsRequest {
        role_name: Some("RoleName".to_owned()),
        account_id: Some("AccountId".to_owned()),
        access_token: Some("AccessToken".to_owned()),
        ..GetRoleCredentialsRequest::default()
    };
    let expected = r"
            GET /federation/credentials?role_name=RoleName&account_id=AccountId HTTP/1.0
            Content-type: application/json
            Accept: application/json
            x-amz-sso_bearer_token: AccessToken
        ";

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
