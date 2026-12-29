//! Upstream: async-aws/sso-oidc tests/Unit/Result/RegisterClientResponseTest.php

use php2rs_async_aws_sso_oidc::result::RegisterClientResponse;

use crate::support::response;

const JSON: &str = r#"{
            "clientId": "_yzkThXVzLWVhc3QtMQEXAMPLECLIENTID",
            "clientIdIssuedAt": 1579725929,
            "clientSecret": "VERYLONGSECRETeyJraWQiOiJrZXktMTU2NDAyODA5OSIsImFsZyI6IkhTMzg0In0",
            "clientSecretExpiresAt": 1587584729
        }"#;

#[test]
fn testRegisterClientResponse() {
    let result = RegisterClientResponse::new(response(JSON));
    assert_eq!(
        result.get_client_id().unwrap().as_deref(),
        Some("_yzkThXVzLWVhc3QtMQEXAMPLECLIENTID")
    );
    assert_eq!(
        result.get_client_secret().unwrap().as_deref(),
        Some("VERYLONGSECRETeyJraWQiOiJrZXktMTU2NDAyODA5OSIsImFsZyI6IkhTMzg0In0")
    );
    assert_eq!(
        result.get_client_id_issued_at().unwrap(),
        Some(1_579_725_929)
    );
    assert_eq!(
        result.get_client_secret_expires_at().unwrap(),
        Some(1_587_584_729)
    );
    assert!(result.get_authorization_endpoint().unwrap().is_none());
    assert!(result.get_token_endpoint().unwrap().is_none());
}
