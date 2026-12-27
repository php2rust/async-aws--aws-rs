//! Upstream: async-aws/kms tests/Unit/Result/GenerateDataKeyResponseTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_kms::result::GenerateDataKeyResponse;

use crate::support::response;

#[test]
fn testGenerateDataKeyResponse() {
    let result = GenerateDataKeyResponse::from_response(response(
        r#"{
            "CiphertextBlob": "PGJpbmFyeSBjaXBoZXJ0ZXh0Pg==",
            "KeyId": "arn:aws:kms:us-east-2:111122223333:key\/1234abcd-12ab-34cd-56ef-1234567890ab",
            "Plaintext": "PGJpbmFyeSBwYWludGV4dD4="
        }"#,
    ));

    assert_eq!(
        result.get_ciphertext_blob().unwrap().as_deref(),
        Some(b"<binary ciphertext>".as_slice())
    );
    assert_eq!(
        result.get_plaintext().unwrap().as_deref(),
        Some(b"<binary paintext>".as_slice())
    );
    assert_eq!(
        result.get_key_id().unwrap().as_deref(),
        Some("arn:aws:kms:us-east-2:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab")
    );
}
