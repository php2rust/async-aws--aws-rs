//! Upstream: async-aws/ses tests/Unit/Result/PutEmailIdentityDkimSigningAttributesResponseTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_ses::result::PutEmailIdentityDkimSigningAttributesResponse;

use crate::support::response;

#[test]
fn testPutEmailIdentityDkimSigningAttributesResponse() {
    let result = PutEmailIdentityDkimSigningAttributesResponse::from_response(response(
        r#"{
            "DkimStatus": "PENDING",
            "DkimTokens": ["token1", "token2", "token3"],
            "SigningHostedZone": "us-east-1.ses.example.aws"
        }"#,
    ));

    assert_eq!(
        result.get_dkim_status().unwrap().as_deref(),
        Some("PENDING")
    );
    assert_eq!(
        result.get_dkim_tokens().unwrap(),
        vec![
            "token1".to_owned(),
            "token2".to_owned(),
            "token3".to_owned()
        ]
    );
    assert_eq!(
        result.get_signing_hosted_zone().unwrap().as_deref(),
        Some("us-east-1.ses.example.aws")
    );
}
