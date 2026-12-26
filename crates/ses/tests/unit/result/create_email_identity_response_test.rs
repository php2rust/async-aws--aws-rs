//! Upstream: async-aws/ses tests/Unit/Result/CreateEmailIdentityResponseTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_ses::result::CreateEmailIdentityResponse;

use crate::support::response;

#[test]
fn testCreateEmailIdentityResponse() {
    let result = CreateEmailIdentityResponse::from_response(response(
        r#"{
            "IdentityType": "DOMAIN",
            "VerifiedForSendingStatus": false,
            "DkimAttributes": {
                "SigningEnabled": true,
                "Status": "PENDING",
                "Tokens": ["token1", "token2", "token3"],
                "SigningAttributesOrigin": "AWS_SES"
            }
        }"#,
    ));

    assert_eq!(
        result.get_identity_type().unwrap().as_deref(),
        Some("DOMAIN")
    );
    assert_eq!(
        result.get_verified_for_sending_status().unwrap(),
        Some(false)
    );
    let dkim_attributes = result.get_dkim_attributes().unwrap().unwrap();
    assert_eq!(dkim_attributes.get_signing_enabled(), Some(true));
    assert_eq!(dkim_attributes.get_status(), Some("PENDING"));
    assert_eq!(
        dkim_attributes.get_tokens(),
        vec![
            "token1".to_owned(),
            "token2".to_owned(),
            "token3".to_owned()
        ]
    );
    assert_eq!(
        dkim_attributes.get_signing_attributes_origin(),
        Some("AWS_SES")
    );
}
