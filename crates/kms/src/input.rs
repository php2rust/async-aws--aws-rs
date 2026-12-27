//! The inputs of the KMS operations. Each builds an
//! `application/x-amz-json-1.1` request whose `X-Amz-Target` names the
//! operation.
//!
//! Upstream: none

mod create_alias_request;
mod create_key_request;
mod decrypt_request;
mod encrypt_request;
mod generate_data_key_request;
mod get_public_key_request;
mod list_aliases_request;
mod sign_request;
mod verify_request;

pub use create_alias_request::CreateAliasRequest;
pub use create_key_request::CreateKeyRequest;
pub use decrypt_request::DecryptRequest;
pub use encrypt_request::EncryptRequest;
pub use generate_data_key_request::GenerateDataKeyRequest;
pub use get_public_key_request::GetPublicKeyRequest;
pub use list_aliases_request::ListAliasesRequest;
pub use sign_request::SignRequest;
pub use verify_request::VerifyRequest;
