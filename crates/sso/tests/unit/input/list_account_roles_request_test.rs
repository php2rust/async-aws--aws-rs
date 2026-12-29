//! Upstream: async-aws/sso tests/Unit/Input/ListAccountRolesRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_sso::input::ListAccountRolesRequest;

#[test]
fn testRequest() {
    let input = ListAccountRolesRequest {
        next_token: Some("eyJuZXh0VG9rZW4iOm51bGx9".to_owned()),
        max_results: Some(50),
        access_token: Some("eyJlbmMiOiJBMjU2R0NNIn0EXAMPLEACCESSTOKEN".to_owned()),
        account_id: Some("123456789011".to_owned()),
        ..ListAccountRolesRequest::default()
    };
    let expected = r"
            GET /assignment/roles?next_token=eyJuZXh0VG9rZW4iOm51bGx9&max_result=50&account_id=123456789011 HTTP/1.0
            Content-Type: application/json
            Accept: application/json
            x-amz-sso_bearer_token: eyJlbmMiOiJBMjU2R0NNIn0EXAMPLEACCESSTOKEN
                ";

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
