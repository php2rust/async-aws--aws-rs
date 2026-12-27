//! Upstream: async-aws/kms tests/Unit/Result/DecryptResponseTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_kms::enums::encryption_algorithm_spec;
use php2rs_async_aws_kms::result::DecryptResponse;

use crate::support::response;

#[test]
fn testDecryptResponse() {
    let result = DecryptResponse::from_response(response(
        r#"{
            "KeyId": "arn:aws:kms:us-west-2:111122223333:key\/1234abcd-12ab-34cd-56ef-1234567890ab",
            "Plaintext": "PGJpbmFyeSBkYXRhPg==",
            "EncryptionAlgorithm": "SYMMETRIC_DEFAULT"
        }"#,
    ));

    assert_eq!(
        result.get_key_id().unwrap().as_deref(),
        Some("arn:aws:kms:us-west-2:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab")
    );
    assert_eq!(
        result.get_plaintext().unwrap().as_deref(),
        Some(b"<binary data>".as_slice())
    );
    assert_eq!(
        result.get_encryption_algorithm().unwrap().as_deref(),
        Some(encryption_algorithm_spec::SYMMETRIC_DEFAULT)
    );
}
