//! Upstream: async-aws/kms tests/Unit/Result/GetPublicKeyResponseTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_kms::result::GetPublicKeyResponse;
use php2rs_compatibility_tools::value::base64;

use crate::support::response;

const PUBLIC_KEY: &str = "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAyP/BlKX04RLmV8Q2VTSgTpJloxi6MBa1KQ3PMpelcRK4qbTX2+KLw1fiRWsoihvKyVDjvCoehSiv3gnHqzXomMYk/9BxZlJV3R7bDCaeNbjgTem3Qgoxe/0MhYjGoGpNkryJnSJXy03Mx8WNA05ZYErvpt5YATaw7wQtJ+Mei6I/OxemaTQ6QqE5ulQ8wYeF96f4me6RYVuMHb5XcYkA1BMv+two3YCxvQ445EsE+HjExGvNL6Ot+g4yS+cwfcWIcU1kdVTTjXxQVqwQ3kRGb3G934XSyl5BeT7ItbTFNZGJVTNq3GAa3mAQv3BMXPsrhhqcZ/u+F+t2VKe93hw1+QIDAQAB";

#[test]
fn testGetPublicKeyResponse() {
    let result = GetPublicKeyResponse::from_response(response(&format!(
        r#"{{
            "CustomerMasterKeySpec": "RSA_4096",
            "EncryptionAlgorithms": [
                "RSAES_OAEP_SHA_1",
                "RSAES_OAEP_SHA_256"
            ],
            "SigningAlgorithms": [
                "RSASSA_PSS_SHA_384",
                "ECDSA_SHA_256"
            ],
            "KeyAgreementAlgorithms": [
                "ECDH"
            ],
            "KeyId": "arn:aws:kms:us-west-2:111122223333:key\/0987dcba-09fe-87dc-65ba-ab0987654321",
            "KeyUsage": "ENCRYPT_DECRYPT",
            "KeySpec": "RSA_4096",
            "PublicKey": "{PUBLIC_KEY}"
        }}"#
    )));

    assert_eq!(
        result.get_key_id().unwrap().as_deref(),
        Some("arn:aws:kms:us-west-2:111122223333:key/0987dcba-09fe-87dc-65ba-ab0987654321")
    );
    assert_eq!(
        base64::encode(&result.get_public_key().unwrap().unwrap()),
        PUBLIC_KEY
    );
    assert_eq!(result.get_key_spec().unwrap().as_deref(), Some("RSA_4096"));
    assert_eq!(
        result.get_key_usage().unwrap().as_deref(),
        Some("ENCRYPT_DECRYPT")
    );
    assert_eq!(
        result.get_encryption_algorithms().unwrap(),
        ["RSAES_OAEP_SHA_1", "RSAES_OAEP_SHA_256"]
    );
    assert_eq!(
        result.get_signing_algorithms().unwrap(),
        ["RSASSA_PSS_SHA_384", "ECDSA_SHA_256"]
    );
    assert_eq!(result.get_key_agreement_algorithms().unwrap(), ["ECDH"]);
}
