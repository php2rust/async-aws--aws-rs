//! `KmsClient`: the operations of AWS Key Management Service.
//!
//! Upstream: async-aws/kms src/KmsClient.php

use php2rs_async_aws_core::abstract_api::{AbstractApi, ApiDefinition, EndpointMetadata};
use php2rs_async_aws_core::aws_client_factory::ServiceClient;
use php2rs_async_aws_core::aws_error::{AwsErrorFactoryInterface, JsonRpcAwsErrorFactory};
use php2rs_async_aws_core::configuration::{Configuration, DEFAULT_REGION};
use php2rs_async_aws_core::credentials::CredentialProvider;
use php2rs_async_aws_core::exception::{HttpExceptionClass, Result};
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::request_context::RequestContext;
use php2rs_async_aws_core::response::Response;
use php2rs_async_aws_core::result::{MockableResult as _, ResultBase};
use php2rs_async_aws_core::{Shared, SharedHttpClient, SharedLogger};

use crate::exception::{
    ALREADY_EXISTS, CLOUD_HSM_CLUSTER_INVALID_CONFIGURATION, CUSTOM_KEY_STORE_INVALID_STATE,
    CUSTOM_KEY_STORE_NOT_FOUND, DEPENDENCY_TIMEOUT, DISABLED, DRY_RUN_OPERATION, INCORRECT_KEY,
    INVALID_ALIAS_NAME, INVALID_ARN, INVALID_CIPHERTEXT, INVALID_GRANT_TOKEN, INVALID_KEY_USAGE,
    INVALID_MARKER, KEY_UNAVAILABLE, KMS_INTERNAL, KMS_INVALID_SIGNATURE, KMS_INVALID_STATE,
    LIMIT_EXCEEDED, MALFORMED_POLICY_DOCUMENT, NOT_FOUND, TAG, UNSUPPORTED_OPERATION,
    XKS_KEY_ALREADY_IN_USE, XKS_KEY_INVALID_CONFIGURATION, XKS_KEY_NOT_FOUND,
};
use crate::input::{
    CreateAliasRequest, CreateKeyRequest, DecryptRequest, EncryptRequest, GenerateDataKeyRequest,
    GetPublicKeyRequest, ListAliasesRequest, SignRequest, VerifyRequest,
};
use crate::result::{
    CreateKeyResponse, DecryptResponse, EncryptResponse, GenerateDataKeyResponse,
    GetPublicKeyResponse, ListAliasesResponse, SignResponse, VerifyResponse,
};

/// An operation's exception mapping: AWS error code => class.
type Mapping = Vec<(&'static str, HttpExceptionClass)>;

/// The regions whose FIPS endpoint is
/// `https://kms-fips.<region>.amazonaws.com`, each with the suffix `-fips`.
const FIPS_REGIONS: [&str; 34] = [
    "af-south-1-fips",
    "ap-east-1-fips",
    "ap-northeast-1-fips",
    "ap-northeast-2-fips",
    "ap-northeast-3-fips",
    "ap-south-1-fips",
    "ap-south-2-fips",
    "ap-southeast-1-fips",
    "ap-southeast-2-fips",
    "ap-southeast-3-fips",
    "ap-southeast-4-fips",
    "ap-southeast-5-fips",
    "ap-southeast-7-fips",
    "ca-central-1-fips",
    "ca-west-1-fips",
    "eu-central-1-fips",
    "eu-central-2-fips",
    "eu-north-1-fips",
    "eu-south-1-fips",
    "eu-south-2-fips",
    "eu-west-1-fips",
    "eu-west-2-fips",
    "eu-west-3-fips",
    "il-central-1-fips",
    "me-central-1-fips",
    "me-south-1-fips",
    "mx-central-1-fips",
    "sa-east-1-fips",
    "us-east-1-fips",
    "us-east-2-fips",
    "us-west-1-fips",
    "us-west-2-fips",
    "us-gov-east-1-fips",
    "us-gov-west-1-fips",
];

/// The KMS endpoints and error format.
struct KmsDefinition;

impl ApiDefinition for KmsDefinition {
    fn class(&self) -> &'static str {
        "AsyncAws\\Kms\\KmsClient"
    }

    fn service_code(&self) -> &'static str {
        "kms"
    }

    fn get_aws_error_factory(&self) -> Shared<dyn AwsErrorFactoryInterface> {
        Shared::new(JsonRpcAwsErrorFactory)
    }

    fn get_endpoint_metadata(&self, region: Option<&str>) -> Result<EndpointMetadata> {
        let region = region.unwrap_or(DEFAULT_REGION);
        let (endpoint, sign_region) = match region {
            "ProdFips" | "us-isof-east-1-fips" => (
                "https://kms-fips.us-isof-east-1.csp.hci.ic.gov".to_owned(),
                "us-isof-east-1",
            ),
            "cn-north-1" | "cn-northwest-1" => {
                (format!("https://kms.{region}.amazonaws.com.cn"), region)
            }
            "eusc-de-east-1" => ("https://kms.eusc-de-east-1.amazonaws.eu".to_owned(), region),
            "eu-isoe-west-1" => (
                "https://kms.eu-isoe-west-1.cloud.adc-e.uk".to_owned(),
                region,
            ),
            "us-iso-east-1" | "us-iso-west-1" => {
                (format!("https://kms.{region}.c2s.ic.gov"), region)
            }
            "us-isob-east-1" | "us-isob-west-1" => {
                (format!("https://kms.{region}.sc2s.sgov.gov"), region)
            }
            "us-isof-east-1" | "us-isof-south-1" => {
                (format!("https://kms.{region}.csp.hci.ic.gov"), region)
            }
            "eu-isoe-west-1-fips" => (
                "https://kms-fips.eu-isoe-west-1.cloud.adc-e.uk".to_owned(),
                "eu-isoe-west-1",
            ),
            "us-iso-east-1-fips" => (
                "https://kms-fips.us-iso-east-1.c2s.ic.gov".to_owned(),
                "us-iso-east-1",
            ),
            "us-iso-west-1-fips" => (
                "https://kms-fips.us-iso-west-1.c2s.ic.gov".to_owned(),
                "us-iso-west-1",
            ),
            "us-isob-east-1-fips" => (
                "https://kms-fips.us-isob-east-1.sc2s.sgov.gov".to_owned(),
                "us-isob-east-1",
            ),
            "us-isof-south-1-fips" => (
                "https://kms-fips.us-isof-south-1.csp.hci.ic.gov".to_owned(),
                "us-isof-south-1",
            ),
            _ if FIPS_REGIONS.contains(&region) => {
                let region = region.trim_end_matches("-fips");
                (format!("https://kms-fips.{region}.amazonaws.com"), region)
            }
            _ => (format!("https://kms.{region}.amazonaws.com"), region),
        };
        Ok(EndpointMetadata {
            endpoint,
            sign_region: sign_region.to_owned(),
            sign_service: "kms".to_owned(),
            sign_versions: vec!["v4".to_owned()],
        })
    }
}

/// `KmsClient`. Clones share the client, as PHP passes it by handle.
#[derive(Clone)]
pub struct KmsClient {
    api: Shared<AbstractApi>,
}

impl ServiceClient for KmsClient {
    fn create(
        configuration: Configuration,
        credential_provider: Option<Box<dyn CredentialProvider>>,
        http_client: Option<SharedHttpClient>,
        logger: Option<SharedLogger>,
    ) -> Result<Self> {
        Self::new(configuration, credential_provider, http_client, logger)
    }
}

impl KmsClient {
    /// `new KmsClient($configuration, $credentialProvider, $httpClient,
    /// $logger)`.
    ///
    /// # Errors
    ///
    /// What `AbstractApi`'s constructor throws.
    pub fn new(
        configuration: Configuration,
        credential_provider: Option<Box<dyn CredentialProvider>>,
        http_client: Option<SharedHttpClient>,
        logger: Option<SharedLogger>,
    ) -> Result<Self> {
        Ok(Self {
            api: Shared::new(AbstractApi::new(
                configuration,
                credential_provider,
                http_client,
                logger,
                Box::new(KmsDefinition),
            )?),
        })
    }

    /// The `AbstractApi` part.
    #[must_use]
    pub fn api(&self) -> &AbstractApi {
        &self.api
    }

    /// `getConfiguration()`.
    #[must_use]
    pub fn get_configuration(&self) -> &Configuration {
        self.api.get_configuration()
    }

    fn send(&self, input: &dyn Input, operation: &str, mapping: Mapping) -> Result<Response> {
        self.api.get_response(
            input.request()?,
            Some(RequestContext {
                operation: Some(operation.to_owned()),
                region: input.get_region().map(str::to_owned),
                exception_mapping: mapping,
                ..RequestContext::default()
            }),
        )
    }

    /// `createAlias($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn create_alias(&self, input: &CreateAliasRequest) -> Result<ResultBase> {
        let response = self.send(
            input,
            "CreateAlias",
            vec![
                ("AlreadyExistsException", ALREADY_EXISTS),
                ("DependencyTimeoutException", DEPENDENCY_TIMEOUT),
                ("InvalidAliasNameException", INVALID_ALIAS_NAME),
                ("KMSInternalException", KMS_INTERNAL),
                ("KMSInvalidStateException", KMS_INVALID_STATE),
                ("LimitExceededException", LIMIT_EXCEEDED),
                ("NotFoundException", NOT_FOUND),
            ],
        )?;
        Ok(ResultBase::new(response))
    }

    /// `createKey($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn create_key(&self, input: &CreateKeyRequest) -> Result<CreateKeyResponse> {
        let response = self.send(
            input,
            "CreateKey",
            vec![
                (
                    "CloudHsmClusterInvalidConfigurationException",
                    CLOUD_HSM_CLUSTER_INVALID_CONFIGURATION,
                ),
                (
                    "CustomKeyStoreInvalidStateException",
                    CUSTOM_KEY_STORE_INVALID_STATE,
                ),
                (
                    "CustomKeyStoreNotFoundException",
                    CUSTOM_KEY_STORE_NOT_FOUND,
                ),
                ("DependencyTimeoutException", DEPENDENCY_TIMEOUT),
                ("InvalidArnException", INVALID_ARN),
                ("KMSInternalException", KMS_INTERNAL),
                ("LimitExceededException", LIMIT_EXCEEDED),
                (
                    "MalformedPolicyDocumentException",
                    MALFORMED_POLICY_DOCUMENT,
                ),
                ("TagException", TAG),
                ("UnsupportedOperationException", UNSUPPORTED_OPERATION),
                ("XksKeyAlreadyInUseException", XKS_KEY_ALREADY_IN_USE),
                (
                    "XksKeyInvalidConfigurationException",
                    XKS_KEY_INVALID_CONFIGURATION,
                ),
                ("XksKeyNotFoundException", XKS_KEY_NOT_FOUND),
            ],
        )?;
        Ok(CreateKeyResponse::from_response(response))
    }

    /// `decrypt($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn decrypt(&self, input: &DecryptRequest) -> Result<DecryptResponse> {
        let response = self.send(
            input,
            "Decrypt",
            vec![
                ("DependencyTimeoutException", DEPENDENCY_TIMEOUT),
                ("DisabledException", DISABLED),
                ("DryRunOperationException", DRY_RUN_OPERATION),
                ("IncorrectKeyException", INCORRECT_KEY),
                ("InvalidCiphertextException", INVALID_CIPHERTEXT),
                ("InvalidGrantTokenException", INVALID_GRANT_TOKEN),
                ("InvalidKeyUsageException", INVALID_KEY_USAGE),
                ("KMSInternalException", KMS_INTERNAL),
                ("KMSInvalidStateException", KMS_INVALID_STATE),
                ("KeyUnavailableException", KEY_UNAVAILABLE),
                ("NotFoundException", NOT_FOUND),
            ],
        )?;
        Ok(DecryptResponse::from_response(response))
    }

    /// `encrypt($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn encrypt(&self, input: &EncryptRequest) -> Result<EncryptResponse> {
        let response = self.send(
            input,
            "Encrypt",
            vec![
                ("DependencyTimeoutException", DEPENDENCY_TIMEOUT),
                ("DisabledException", DISABLED),
                ("DryRunOperationException", DRY_RUN_OPERATION),
                ("InvalidGrantTokenException", INVALID_GRANT_TOKEN),
                ("InvalidKeyUsageException", INVALID_KEY_USAGE),
                ("KMSInternalException", KMS_INTERNAL),
                ("KMSInvalidStateException", KMS_INVALID_STATE),
                ("KeyUnavailableException", KEY_UNAVAILABLE),
                ("NotFoundException", NOT_FOUND),
            ],
        )?;
        Ok(EncryptResponse::from_response(response))
    }

    /// `generateDataKey($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn generate_data_key(
        &self,
        input: &GenerateDataKeyRequest,
    ) -> Result<GenerateDataKeyResponse> {
        let response = self.send(
            input,
            "GenerateDataKey",
            vec![
                ("DependencyTimeoutException", DEPENDENCY_TIMEOUT),
                ("DisabledException", DISABLED),
                ("DryRunOperationException", DRY_RUN_OPERATION),
                ("InvalidGrantTokenException", INVALID_GRANT_TOKEN),
                ("InvalidKeyUsageException", INVALID_KEY_USAGE),
                ("KMSInternalException", KMS_INTERNAL),
                ("KMSInvalidStateException", KMS_INVALID_STATE),
                ("KeyUnavailableException", KEY_UNAVAILABLE),
                ("NotFoundException", NOT_FOUND),
            ],
        )?;
        Ok(GenerateDataKeyResponse::from_response(response))
    }

    /// `getPublicKey($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn get_public_key(&self, input: &GetPublicKeyRequest) -> Result<GetPublicKeyResponse> {
        let response = self.send(
            input,
            "GetPublicKey",
            vec![
                ("DependencyTimeoutException", DEPENDENCY_TIMEOUT),
                ("DisabledException", DISABLED),
                ("InvalidArnException", INVALID_ARN),
                ("InvalidGrantTokenException", INVALID_GRANT_TOKEN),
                ("InvalidKeyUsageException", INVALID_KEY_USAGE),
                ("KMSInternalException", KMS_INTERNAL),
                ("KMSInvalidStateException", KMS_INVALID_STATE),
                ("KeyUnavailableException", KEY_UNAVAILABLE),
                ("NotFoundException", NOT_FOUND),
                ("UnsupportedOperationException", UNSUPPORTED_OPERATION),
            ],
        )?;
        Ok(GetPublicKeyResponse::from_response(response))
    }

    /// `listAliases($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn list_aliases(&self, input: &ListAliasesRequest) -> Result<ListAliasesResponse> {
        let response = self.send(
            input,
            "ListAliases",
            vec![
                ("DependencyTimeoutException", DEPENDENCY_TIMEOUT),
                ("InvalidArnException", INVALID_ARN),
                ("InvalidMarkerException", INVALID_MARKER),
                ("KMSInternalException", KMS_INTERNAL),
                ("NotFoundException", NOT_FOUND),
            ],
        )?;
        Ok(ListAliasesResponse::new(
            response,
            self.clone(),
            input.clone(),
        ))
    }

    /// `sign($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn sign(&self, input: &SignRequest) -> Result<SignResponse> {
        let response = self.send(
            input,
            "Sign",
            vec![
                ("DependencyTimeoutException", DEPENDENCY_TIMEOUT),
                ("DisabledException", DISABLED),
                ("DryRunOperationException", DRY_RUN_OPERATION),
                ("InvalidGrantTokenException", INVALID_GRANT_TOKEN),
                ("InvalidKeyUsageException", INVALID_KEY_USAGE),
                ("KMSInternalException", KMS_INTERNAL),
                ("KMSInvalidStateException", KMS_INVALID_STATE),
                ("KeyUnavailableException", KEY_UNAVAILABLE),
                ("NotFoundException", NOT_FOUND),
            ],
        )?;
        Ok(SignResponse::from_response(response))
    }

    /// `verify($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn verify(&self, input: &VerifyRequest) -> Result<VerifyResponse> {
        let response = self.send(
            input,
            "Verify",
            vec![
                ("DependencyTimeoutException", DEPENDENCY_TIMEOUT),
                ("DisabledException", DISABLED),
                ("DryRunOperationException", DRY_RUN_OPERATION),
                ("InvalidGrantTokenException", INVALID_GRANT_TOKEN),
                ("InvalidKeyUsageException", INVALID_KEY_USAGE),
                ("KMSInternalException", KMS_INTERNAL),
                ("KMSInvalidSignatureException", KMS_INVALID_SIGNATURE),
                ("KMSInvalidStateException", KMS_INVALID_STATE),
                ("KeyUnavailableException", KEY_UNAVAILABLE),
                ("NotFoundException", NOT_FOUND),
            ],
        )?;
        Ok(VerifyResponse::from_response(response))
    }
}
