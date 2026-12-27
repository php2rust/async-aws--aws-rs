//! Upstream: async-aws/kms tests/Unit/Result/CreateKeyResponseTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_kms::enums::{encryption_algorithm_spec, key_spec, key_usage_type};
use php2rs_async_aws_kms::result::CreateKeyResponse;

use crate::support::response;

#[test]
fn testCreateKeyResponse() {
    let result = CreateKeyResponse::from_response(response(
        r#"{
            "KeyMetadata": {
                "AWSAccountId": "111122223333",
                "Arn": "arn:aws:kms:us-east-2:111122223333:key\/1234abcd-12ab-34cd-56ef-1234567890ab",
                "CreationDate": "2017-07-05T14:04:55-07:00",
                "CustomerMasterKeySpec": "SYMMETRIC_DEFAULT",
                "Description": "",
                "Enabled": true,
                "EncryptionAlgorithms": [
                    "SYMMETRIC_DEFAULT"
                ],
                "KeyId": "1234abcd-12ab-34cd-56ef-1234567890ab",
                "KeyManager": "CUSTOMER",
                "KeySpec": "SYMMETRIC_DEFAULT",
                "KeyState": "Enabled",
                "KeyUsage": "ENCRYPT_DECRYPT",
                "MultiRegion": false,
                "Origin": "AWS_KMS"
            }
        }"#,
    ));

    assert_eq!(
        result.get_key_metadata().unwrap().unwrap().get_key_id(),
        "1234abcd-12ab-34cd-56ef-1234567890ab"
    );
    assert_eq!(
        result.get_key_metadata().unwrap().unwrap().get_key_spec(),
        Some(key_spec::SYMMETRIC_DEFAULT)
    );
    assert_eq!(
        result.get_key_metadata().unwrap().unwrap().get_key_usage(),
        Some(key_usage_type::ENCRYPT_DECRYPT)
    );
    assert_eq!(
        result
            .get_key_metadata()
            .unwrap()
            .unwrap()
            .get_encryption_algorithms(),
        vec![encryption_algorithm_spec::SYMMETRIC_DEFAULT.to_owned()]
    );
}
