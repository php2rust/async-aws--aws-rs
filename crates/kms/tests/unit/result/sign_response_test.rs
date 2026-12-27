//! Upstream: async-aws/kms tests/Unit/Result/SignResponseTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_kms::result::SignResponse;

use crate::support::response;

#[test]
fn testSignResponse() {
    let result = SignResponse::from_response(response(
        r#"{
            "KeyId": "arn:aws:kms:us-east-2:111122223333:key\/1234abcd-12ab-34cd-56ef-1234567890ab",
            "Signature": "<binary data>",
            "SigningAlgorithm": "ECDSA_SHA_384"
        }"#,
    ));

    assert_eq!(
        result.get_key_id().unwrap().as_deref(),
        Some("arn:aws:kms:us-east-2:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab")
    );
    assert_eq!(
        result.get_signing_algorithm().unwrap().as_deref(),
        Some("ECDSA_SHA_384")
    );
}
