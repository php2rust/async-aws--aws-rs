//! Upstream: async-aws/kms tests/Integration/KmsClientTest.php

use std::env;

use php2rs_async_aws_core::configuration::Configuration;
use php2rs_async_aws_core::credentials::NullProvider;
use php2rs_async_aws_kms::KmsClient;
use php2rs_async_aws_kms::enums::{
    data_key_spec, key_spec, key_usage_type, message_type, origin_type, signing_algorithm_spec,
};
use php2rs_async_aws_kms::input::{
    CreateAliasRequest, CreateKeyRequest, DecryptRequest, EncryptRequest, GenerateDataKeyRequest,
    GetPublicKeyRequest, ListAliasesRequest, SignRequest, VerifyRequest,
};
use php2rs_async_aws_kms::value_object::{KeyMetadata, Tag};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

const MESSAGE: &[u8] = b"<message to be signed>";

/// `getClient()`, or `None` without a server.
fn client() -> Option<KmsClient> {
    let Ok(endpoint) = env::var("ASYNC_AWS_KMS_TEST_ENDPOINT") else {
        eprintln!("skipped: ASYNC_AWS_KMS_TEST_ENDPOINT is not set");
        return None;
    };
    let mut configuration = PhpArray::new();
    configuration.insert(Key::from("endpoint"), Value::from(endpoint.as_str()));
    let client = KmsClient::new(
        Configuration::create(&configuration).unwrap(),
        Some(Box::new(NullProvider)),
        None,
        None,
    );
    Some(client.unwrap())
}

/// `$client->createKey(['KeyUsage' => $usage, 'KeySpec' => $spec])
/// ->getKeyMetadata()`.
fn create_key(client: &KmsClient, usage: &str, spec: Option<&str>) -> KeyMetadata {
    let input = CreateKeyRequest {
        key_usage: Some(usage.to_owned()),
        key_spec: spec.map(str::to_owned),
        ..CreateKeyRequest::default()
    };
    let key = client.create_key(&input).unwrap();
    key.get_key_metadata().unwrap().unwrap()
}

fn encryption_key(client: &KmsClient) -> KeyMetadata {
    create_key(client, key_usage_type::ENCRYPT_DECRYPT, None)
}

fn sign_request(key: &KeyMetadata) -> SignRequest {
    SignRequest {
        key_id: Some(key.get_key_id().to_owned()),
        message: Some(MESSAGE.to_vec()),
        message_type: Some(message_type::RAW.to_owned()),
        signing_algorithm: Some(signing_algorithm_spec::RSASSA_PSS_SHA_512.to_owned()),
        ..SignRequest::default()
    }
}

/// `alias/demo-` and a text of its own for each key.
fn alias_request(key: &KeyMetadata) -> CreateAliasRequest {
    CreateAliasRequest {
        alias_name: Some(format!("alias/demo-{}", key.get_key_id())),
        target_key_id: Some(key.get_key_id().to_owned()),
        ..CreateAliasRequest::default()
    }
}

#[test]
fn testCreateAlias() {
    let Some(client) = client() else { return };
    let key = encryption_key(&client);
    let result = client.create_alias(&alias_request(&key)).unwrap();
    assert!(result.resolve(None).unwrap());
}

#[test]
fn testCreateKey() {
    let Some(client) = client() else { return };
    let input = CreateKeyRequest {
        description: Some("My key".to_owned()),
        key_usage: Some(key_usage_type::ENCRYPT_DECRYPT.to_owned()),
        key_spec: Some(key_spec::SYMMETRIC_DEFAULT.to_owned()),
        origin: Some(origin_type::AWS_KMS.to_owned()),
        tags: Some(vec![Tag {
            tag_key: "CreatedBy".to_owned(),
            tag_value: "ExampleUser".to_owned(),
        }]),
        multi_region: Some(false),
        ..CreateKeyRequest::default()
    };
    let result = client.create_key(&input).unwrap();
    result.base().resolve(None).unwrap();

    let key = result.get_key_metadata().unwrap().unwrap();
    assert_eq!(key.get_enabled(), Some(true));
    assert_eq!(key.get_description(), Some("My key"));
    assert!(key.get_deletion_date().is_none());
}

#[test]
fn testDecrypt() {
    let Some(client) = client() else { return };
    let key = encryption_key(&client);
    let encrypted = client
        .encrypt(&EncryptRequest {
            key_id: Some(key.get_key_id().to_owned()),
            plaintext: Some(b"hello world".to_vec()),
            ..EncryptRequest::default()
        })
        .unwrap();

    let input = DecryptRequest {
        key_id: Some(key.get_key_id().to_owned()),
        ciphertext_blob: encrypted.get_ciphertext_blob().unwrap(),
        ..DecryptRequest::default()
    };
    let result = client.decrypt(&input).unwrap();
    result.base().resolve(None).unwrap();

    assert_eq!(
        result.get_plaintext().unwrap().as_deref(),
        Some(b"hello world".as_slice())
    );
}

#[test]
fn testEncrypt() {
    let Some(client) = client() else { return };
    let key = encryption_key(&client);
    let input = EncryptRequest {
        key_id: Some(key.get_key_id().to_owned()),
        plaintext: Some(b"hello world".to_vec()),
        ..EncryptRequest::default()
    };
    let result = client.encrypt(&input).unwrap();
    result.base().resolve(None).unwrap();

    let ciphertext = result.get_ciphertext_blob().unwrap().unwrap();
    assert!(ciphertext.starts_with(b"Karn:aws:kms:"));
}

#[test]
fn testGenerateDataKey() {
    let Some(client) = client() else { return };
    let key = encryption_key(&client);
    let input = GenerateDataKeyRequest {
        key_id: Some(key.get_key_id().to_owned()),
        key_spec: Some(data_key_spec::AES_256.to_owned()),
        ..GenerateDataKeyRequest::default()
    };
    let result = client.generate_data_key(&input).unwrap();
    result.base().resolve(None).unwrap();

    let ciphertext = result.get_ciphertext_blob().unwrap().unwrap();
    assert!(ciphertext.starts_with(b"Karn:aws:kms:"));
}

#[test]
fn testGetPublicKey() {
    let Some(client) = client() else { return };
    let key = create_key(
        &client,
        key_usage_type::ENCRYPT_DECRYPT,
        Some(key_spec::RSA_4096),
    );
    let input = GetPublicKeyRequest {
        key_id: key.get_arn().map(str::to_owned),
        ..GetPublicKeyRequest::default()
    };
    let result = client.get_public_key(&input).unwrap();
    result.base().resolve(None).unwrap();

    assert_eq!(result.get_public_key().unwrap().unwrap().len(), 550);
    assert_eq!(result.get_key_id().unwrap().as_deref(), key.get_arn());
    assert_eq!(
        result.get_key_spec().unwrap().as_deref(),
        Some(key_spec::RSA_4096)
    );
    assert_eq!(
        result.get_key_usage().unwrap().as_deref(),
        Some(key_usage_type::ENCRYPT_DECRYPT)
    );
}

#[test]
fn testListAliases() {
    let Some(client) = client() else { return };
    let key = encryption_key(&client);
    let input = ListAliasesRequest {
        key_id: Some(key.get_key_id().to_owned()),
        ..ListAliasesRequest::default()
    };
    let result = client.list_aliases(&input).unwrap();
    assert_eq!(result.get_iterator().count(), 0);

    let alias = alias_request(&key);
    client.create_alias(&alias).unwrap().resolve(None).unwrap();

    let result = client.list_aliases(&input).unwrap();
    let aliases: Vec<_> = result.get_iterator().map(Result::unwrap).collect();
    assert_eq!(aliases.len(), 1);
    assert_eq!(aliases[0].get_alias_name(), alias.alias_name.as_deref());
}

#[test]
fn testSign() {
    let Some(client) = client() else { return };
    let key = create_key(
        &client,
        key_usage_type::SIGN_VERIFY,
        Some(key_spec::RSA_4096),
    );
    let result = client.sign(&sign_request(&key)).unwrap();
    result.base().resolve(None).unwrap();

    assert_eq!(result.get_key_id().unwrap().as_deref(), key.get_arn());
    assert_eq!(
        result.get_signing_algorithm().unwrap().as_deref(),
        Some("RSASSA_PSS_SHA_512")
    );
}

#[test]
fn testVerify() {
    let Some(client) = client() else { return };
    let key = create_key(
        &client,
        key_usage_type::SIGN_VERIFY,
        Some(key_spec::RSA_4096),
    );
    let signed = client.sign(&sign_request(&key)).unwrap();

    let input = VerifyRequest {
        key_id: key.get_arn().map(str::to_owned),
        message: Some(MESSAGE.to_vec()),
        message_type: Some(message_type::RAW.to_owned()),
        signature: signed.get_signature().unwrap(),
        signing_algorithm: Some(signing_algorithm_spec::RSASSA_PSS_SHA_512.to_owned()),
        dry_run: Some(false),
        ..VerifyRequest::default()
    };
    let result = client.verify(&input).unwrap();
    result.base().resolve(None).unwrap();

    assert_eq!(result.get_key_id().unwrap().as_deref(), key.get_arn());
    assert_eq!(result.get_signature_valid().unwrap(), Some(true));
    assert_eq!(
        result.get_signing_algorithm().unwrap().as_deref(),
        Some(signing_algorithm_spec::RSASSA_PSS_SHA_512)
    );
}
