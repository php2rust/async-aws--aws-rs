//! Upstream: async-aws/sso-oidc tests/Unit/SsoOidcClientTest.php

use php2rs_async_aws_sso_oidc::input::{
    CreateTokenRequest, RegisterClientRequest, StartDeviceAuthorizationRequest,
};

use crate::support::client;

#[test]
fn testCreateToken() {
    let input = CreateTokenRequest {
        client_id: Some("_yzkThXVzLWVhc3QtMQEXAMPLECLIENTID".to_owned()),
        client_secret: Some(
            "VERYLONGSECRETeyJraWQiOiJrZXktMTU2NDAyODA5OSIsImFsZyI6IkhTMzg0In0".to_owned(),
        ),
        grant_type: Some("urn:ietf:params:oauth:grant-type:device_code".to_owned()),
        ..CreateTokenRequest::default()
    };
    let result = client().create_token(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testRegisterClient() {
    let input = RegisterClientRequest {
        client_name: Some("My IDE Plugin".to_owned()),
        client_type: Some("public".to_owned()),
        ..RegisterClientRequest::default()
    };
    let result = client().register_client(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testStartDeviceAuthorization() {
    let input = StartDeviceAuthorizationRequest {
        client_id: Some("_yzkThXVzLWVhc3QtMQEXAMPLECLIENTID".to_owned()),
        client_secret: Some(
            "VERYLONGSECRETeyJraWQiOiJrZXktMTU2NDAyODA5OSIsImFsZyI6IkhTMzg0In0".to_owned(),
        ),
        start_url: Some("https://identitycenter.amazonaws.com/ssoins-111111111111".to_owned()),
        ..StartDeviceAuthorizationRequest::default()
    };
    let result = client().start_device_authorization(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}
