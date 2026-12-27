//! Upstream: async-aws/kms tests/Unit/KmsClientTest.php

use php2rs_async_aws_kms::enums::signing_algorithm_spec;
use php2rs_async_aws_kms::input::{
    CreateAliasRequest, CreateKeyRequest, DecryptRequest, EncryptRequest, GenerateDataKeyRequest,
    GetPublicKeyRequest, ListAliasesRequest, SignRequest, VerifyRequest,
};

use crate::support::client;

#[test]
fn testCreateAlias() {
    let input = CreateAliasRequest {
        alias_name: Some("change me".to_owned()),
        target_key_id: Some("change me".to_owned()),
        ..CreateAliasRequest::default()
    };
    let result = client().create_alias(&input).unwrap();
    assert!(!result.info().unwrap().resolved);
}

#[test]
fn testCreateKey() {
    let input = CreateKeyRequest::default();
    let result = client().create_key(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testDecrypt() {
    let input = DecryptRequest {
        ciphertext_blob: Some(b"change me".to_vec()),
        ..DecryptRequest::default()
    };
    let result = client().decrypt(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testEncrypt() {
    let input = EncryptRequest {
        key_id: Some("change me".to_owned()),
        plaintext: Some(b"change me".to_vec()),
        ..EncryptRequest::default()
    };
    let result = client().encrypt(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testGenerateDataKey() {
    let input = GenerateDataKeyRequest {
        key_id: Some("change me".to_owned()),
        ..GenerateDataKeyRequest::default()
    };
    let result = client().generate_data_key(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testGetPublicKey() {
    let input = GetPublicKeyRequest {
        key_id: Some("change me".to_owned()),
        ..GetPublicKeyRequest::default()
    };
    let result = client().get_public_key(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testListAliases() {
    let input = ListAliasesRequest::default();
    let result = client().list_aliases(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testSign() {
    let input = SignRequest {
        key_id: Some("signing_key".to_owned()),
        message: Some(b"<message to be signed>".to_vec()),
        signing_algorithm: Some(signing_algorithm_spec::RSASSA_PSS_SHA_512.to_owned()),
        ..SignRequest::default()
    };
    let result = client().sign(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testVerify() {
    let input = VerifyRequest {
        key_id: Some("signing_key".to_owned()),
        message: Some(b"<message to be signed>".to_vec()),
        signature: Some(b"change me".to_vec()),
        signing_algorithm: Some(signing_algorithm_spec::RSASSA_PSS_SHA_512.to_owned()),
        ..VerifyRequest::default()
    };
    let result = client().verify(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}
