//! Bodies and error messages of inputs, as async-aws/kms 1.12.1 gives them
//! in PHP.
//!
//! Upstream: none

use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_kms::enums::{dry_run_modifier_type, key_encryption_mechanism};
use php2rs_async_aws_kms::input::{
    DecryptRequest, EncryptRequest, GenerateDataKeyRequest, ListAliasesRequest,
};
use php2rs_async_aws_kms::value_object::RecipientInfo;

fn body(input: &dyn Input) -> String {
    let request = input.request().unwrap();
    String::from_utf8(request.get_body().stringify().unwrap()).unwrap()
}

fn message(input: &dyn Input) -> String {
    input.request().unwrap_err().get_message().to_owned()
}

#[test]
fn a_body_has_binary_data_maps_and_lists() {
    let input = DecryptRequest {
        ciphertext_blob: Some(b"\0\xff".to_vec()),
        encryption_context: Some(Vec::new()),
        grant_tokens: Some(Vec::new()),
        recipient: Some(RecipientInfo {
            key_encryption_algorithm: Some(key_encryption_mechanism::RSAES_OAEP_SHA_256.to_owned()),
            attestation_document: Some(b"doc".to_vec()),
        }),
        dry_run: Some(true),
        dry_run_modifiers: Some(vec![dry_run_modifier_type::IGNORE_CIPHERTEXT.to_owned()]),
        ..DecryptRequest::default()
    };
    assert_eq!(
        body(&input),
        r#"{"CiphertextBlob":"AP8=","EncryptionContext":{},"GrantTokens":[],"Recipient":{"KeyEncryptionAlgorithm":"RSAES_OAEP_SHA_256","AttestationDocument":"ZG9j"},"DryRun":true,"DryRunModifiers":["IGNORE_CIPHERTEXT"]}"#
    );
    assert_eq!(body(&ListAliasesRequest::default()), "{}");
    let input = GenerateDataKeyRequest {
        key_id: Some("k".to_owned()),
        number_of_bytes: Some(16),
        ..GenerateDataKeyRequest::default()
    };
    assert_eq!(body(&input), r#"{"KeyId":"k","NumberOfBytes":16}"#);
}

#[test]
fn a_required_field_is_checked() {
    let mut input = EncryptRequest::default();
    assert_eq!(
        message(&input),
        r#"Missing parameter "KeyId" for "AsyncAws\Kms\Input\EncryptRequest". The value cannot be null."#
    );
    input.key_id = Some("k".to_owned());
    assert_eq!(
        message(&input),
        r#"Missing parameter "Plaintext" for "AsyncAws\Kms\Input\EncryptRequest". The value cannot be null."#
    );
}

#[test]
fn a_name_that_an_enum_does_not_know_is_refused() {
    let input = EncryptRequest {
        key_id: Some("k".to_owned()),
        plaintext: Some(b"p".to_vec()),
        encryption_algorithm: Some("x".to_owned()),
        ..EncryptRequest::default()
    };
    assert_eq!(
        message(&input),
        r#"Invalid parameter "EncryptionAlgorithm" for "AsyncAws\Kms\Input\EncryptRequest". The value "x" is not a valid "EncryptionAlgorithmSpec"."#
    );
    let input = DecryptRequest {
        dry_run_modifiers: Some(vec!["x".to_owned()]),
        ..DecryptRequest::default()
    };
    assert_eq!(
        message(&input),
        r#"Invalid parameter "DryRunModifiers" for "AsyncAws\Kms\Input\DecryptRequest". The value "x" is not a valid "DryRunModifierType"."#
    );
    let input = DecryptRequest {
        recipient: Some(RecipientInfo {
            key_encryption_algorithm: Some("x".to_owned()),
            ..RecipientInfo::default()
        }),
        ..DecryptRequest::default()
    };
    assert_eq!(
        message(&input),
        r#"Invalid parameter "KeyEncryptionAlgorithm" for "AsyncAws\Kms\ValueObject\RecipientInfo". The value "x" is not a valid "KeyEncryptionMechanism"."#
    );
}
