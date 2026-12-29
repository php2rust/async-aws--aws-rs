//! Upstream: async-aws/sso-oidc tests/Unit/Input/StartDeviceAuthorizationRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_sso_oidc::input::StartDeviceAuthorizationRequest;

#[test]
fn testRequest() {
    let input = StartDeviceAuthorizationRequest {
        client_id: Some("_yzkThXVzLWVhc3QtMQEXAMPLECLIENTID".to_owned()),
        client_secret: Some(
            "VERYLONGSECRETeyJraWQiOiJrZXktMTU2NDAyODA5OSIsImFsZyI6IkhTMzg0In0".to_owned(),
        ),
        start_url: Some("https://identitycenter.amazonaws.com/ssoins-111111111111".to_owned()),
        ..StartDeviceAuthorizationRequest::default()
    };
    let expected = r#"
            POST /device_authorization HTTP/1.0
            Content-Type: application/json
            Accept: application/json

            {
            "clientId": "_yzkThXVzLWVhc3QtMQEXAMPLECLIENTID",
            "clientSecret": "VERYLONGSECRETeyJraWQiOiJrZXktMTU2NDAyODA5OSIsImFsZyI6IkhTMzg0In0",
            "startUrl": "https:\/\/identitycenter.amazonaws.com\/ssoins-111111111111"
        }
                "#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
