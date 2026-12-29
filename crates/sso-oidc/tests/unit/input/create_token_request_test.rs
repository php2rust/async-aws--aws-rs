//! Upstream: async-aws/sso-oidc tests/Unit/Input/CreateTokenRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_sso_oidc::input::CreateTokenRequest;

#[test]
fn testRequest() {
    let input = CreateTokenRequest {
        client_id: Some("_yzkThXVzLWVhc3QtMQEXAMPLECLIENTID".to_owned()),
        client_secret: Some(
            "VERYLONGSECRETeyJraWQiOiJrZXktMTU2NDAyODA5OSIsImFsZyI6IkhTMzg0In0".to_owned(),
        ),
        grant_type: Some("urn:ietf:params:oauth:grant-type:device-code".to_owned()),
        device_code: Some(
            "yJraWQiOiJrZXktMTU2Njk2ODA4OCIsImFsZyI6IkhTMzIn0EXAMPLEDEVICECODE".to_owned(),
        ),
        ..CreateTokenRequest::default()
    };
    let expected = r#"
            POST /token HTTP/1.0
            Content-Type: application/json
            Accept: application/json

            {
                "clientId": "_yzkThXVzLWVhc3QtMQEXAMPLECLIENTID",
                "clientSecret": "VERYLONGSECRETeyJraWQiOiJrZXktMTU2NDAyODA5OSIsImFsZyI6IkhTMzg0In0",
                "deviceCode": "yJraWQiOiJrZXktMTU2Njk2ODA4OCIsImFsZyI6IkhTMzIn0EXAMPLEDEVICECODE",
                "grantType": "urn:ietf:params:oauth:grant-type:device-code"
            }
        "#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
