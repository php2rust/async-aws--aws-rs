//! The STS client that the credential providers use: `AssumeRole`,
//! `AssumeRoleWithWebIdentity` and `GetCallerIdentity`.
//!
//! Upstream: async-aws/core src/Sts/StsClient.php src/Sts/Input/AssumeRoleRequest.php src/Sts/Input/AssumeRoleWithWebIdentityRequest.php src/Sts/Input/GetCallerIdentityRequest.php src/Sts/Result/AssumeRoleResponse.php src/Sts/Result/AssumeRoleWithWebIdentityResponse.php src/Sts/Result/GetCallerIdentityResponse.php src/Sts/ValueObject/AssumedRoleUser.php src/Sts/ValueObject/Credentials.php src/Sts/ValueObject/PolicyDescriptorType.php src/Sts/ValueObject/Tag.php src/Sts/ValueObject/ProvidedContext.php src/Sts/Exception/ExpiredTokenException.php src/Sts/Exception/IDPCommunicationErrorException.php src/Sts/Exception/IDPRejectedClaimException.php src/Sts/Exception/InvalidIdentityTokenException.php src/Sts/Exception/MalformedPolicyDocumentException.php src/Sts/Exception/PackedPolicyTooLargeException.php src/Sts/Exception/RegionDisabledException.php

use crate::aws_client_factory::ServiceClient;
use php2rs_compatibility_tools::date::DateTimeImmutable;
use php2rs_compatibility_tools::dom::Document;
use php2rs_compatibility_tools::value::{PhpArray, Value, ops, url};

use crate::abstract_api::{AbstractApi, ApiDefinition, EndpointMetadata};
use crate::aws_error::{AwsErrorFactoryInterface, XmlAwsErrorFactory};
use crate::configuration::Configuration;
use crate::credentials::CredentialProvider;
use crate::exception::{Error, HttpExceptionClass, HttpKind, Result};
use crate::input::Input;
use crate::request::Request;
use crate::request_context::RequestContext;
use crate::response::Response;
use crate::result::{LazyResult, MockableResult, ResultBase};
use crate::{Shared, SharedHttpClient, SharedLogger, stream, xml};

const EXPIRED_TOKEN: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Core\\Sts\\Exception\\ExpiredTokenException",
    HttpKind::Client,
);
const IDP_COMMUNICATION_ERROR: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Core\\Sts\\Exception\\IDPCommunicationErrorException",
    HttpKind::Client,
);
const IDP_REJECTED_CLAIM: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Core\\Sts\\Exception\\IDPRejectedClaimException",
    HttpKind::Client,
);
const INVALID_IDENTITY_TOKEN: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Core\\Sts\\Exception\\InvalidIdentityTokenException",
    HttpKind::Client,
);
const MALFORMED_POLICY_DOCUMENT: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Core\\Sts\\Exception\\MalformedPolicyDocumentException",
    HttpKind::Client,
);
const PACKED_POLICY_TOO_LARGE: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Core\\Sts\\Exception\\PackedPolicyTooLargeException",
    HttpKind::Client,
);
const REGION_DISABLED: HttpExceptionClass = HttpExceptionClass::new(
    "AsyncAws\\Core\\Sts\\Exception\\RegionDisabledException",
    HttpKind::Client,
);

/// `PolicyDescriptorType`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PolicyDescriptorType {
    /// `arn`.
    pub arn: Option<String>,
}

/// `Tag`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tag {
    /// `Key` (required).
    pub key: Option<String>,
    /// `Value` (required).
    pub value: Option<String>,
}

/// `ProvidedContext`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProvidedContext {
    /// `ProviderArn`.
    pub provider_arn: Option<String>,
    /// `ContextAssertion`.
    pub context_assertion: Option<String>,
}

/// The query-protocol body: `Action`, `Version` and the payload, form
/// encoded (`PHP_QUERY_RFC1738`).
fn form_request(action: &str, payload: Vec<(String, Value)>) -> Request {
    let mut body = PhpArray::new();
    body.insert("Action", action.into());
    body.insert("Version", "2011-06-15".into());
    for (key, value) in payload {
        body.insert(key, value);
    }
    let body = url::http_build_query(&body, b"&").unwrap_or_default();
    Request::new(
        "POST",
        "/",
        Vec::new(),
        vec![(
            "content-type".to_owned(),
            "application/x-www-form-urlencoded".to_owned(),
        )],
        stream::create(Some(&body)),
        "",
    )
}

fn missing(name: &str, class: &str) -> Error {
    Error::invalid_argument(format!(
        "Missing parameter \"{name}\" for \"{class}\". The value cannot be null."
    ))
}

fn policy_arns(
    payload: &mut Vec<(String, Value)>,
    policy_arns: Option<&Vec<PolicyDescriptorType>>,
) {
    for (index, policy) in policy_arns.into_iter().flatten().enumerate() {
        if let Some(arn) = &policy.arn {
            payload.push((
                format!("PolicyArns.member.{}.arn", index + 1),
                arn.as_str().into(),
            ));
        }
    }
}

/// `AssumeRoleRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AssumeRoleRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `RoleArn` (required).
    pub role_arn: Option<String>,
    /// `RoleSessionName` (required).
    pub role_session_name: Option<String>,
    /// `PolicyArns`.
    pub policy_arns: Option<Vec<PolicyDescriptorType>>,
    /// `Policy`.
    pub policy: Option<String>,
    /// `DurationSeconds`.
    pub duration_seconds: Option<i64>,
    /// `Tags`.
    pub tags: Option<Vec<Tag>>,
    /// `TransitiveTagKeys`.
    pub transitive_tag_keys: Option<Vec<String>>,
    /// `ExternalId`.
    pub external_id: Option<String>,
    /// `SerialNumber`.
    pub serial_number: Option<String>,
    /// `TokenCode`.
    pub token_code: Option<String>,
    /// `SourceIdentity`.
    pub source_identity: Option<String>,
    /// `ProvidedContexts`.
    pub provided_contexts: Option<Vec<ProvidedContext>>,
}

impl Input for AssumeRoleRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        const CLASS: &str = "AsyncAws\\Core\\Sts\\Input\\AssumeRoleRequest";
        let mut payload = Vec::new();
        let role_arn = self
            .role_arn
            .as_deref()
            .ok_or_else(|| missing("RoleArn", CLASS))?;
        payload.push(("RoleArn".to_owned(), role_arn.into()));
        let session = self
            .role_session_name
            .as_deref()
            .ok_or_else(|| missing("RoleSessionName", CLASS))?;
        payload.push(("RoleSessionName".to_owned(), session.into()));
        policy_arns(&mut payload, self.policy_arns.as_ref());
        if let Some(policy) = &self.policy {
            payload.push(("Policy".to_owned(), policy.as_str().into()));
        }
        if let Some(duration) = self.duration_seconds {
            payload.push(("DurationSeconds".to_owned(), Value::Int(duration)));
        }
        for (index, tag) in self.tags.iter().flatten().enumerate() {
            let key = tag
                .key
                .as_deref()
                .ok_or_else(|| missing("Key", "AsyncAws\\Core\\Sts\\ValueObject\\Tag"))?;
            let value = tag
                .value
                .as_deref()
                .ok_or_else(|| missing("Value", "AsyncAws\\Core\\Sts\\ValueObject\\Tag"))?;
            payload.push((format!("Tags.member.{}.Key", index + 1), key.into()));
            payload.push((format!("Tags.member.{}.Value", index + 1), value.into()));
        }
        for (index, key) in self.transitive_tag_keys.iter().flatten().enumerate() {
            payload.push((
                format!("TransitiveTagKeys.member.{}", index + 1),
                key.as_str().into(),
            ));
        }
        for (name, value) in [
            ("ExternalId", &self.external_id),
            ("SerialNumber", &self.serial_number),
            ("TokenCode", &self.token_code),
            ("SourceIdentity", &self.source_identity),
        ] {
            if let Some(value) = value {
                payload.push((name.to_owned(), value.as_str().into()));
            }
        }
        for (index, context) in self.provided_contexts.iter().flatten().enumerate() {
            if let Some(arn) = &context.provider_arn {
                payload.push((
                    format!("ProvidedContexts.member.{}.ProviderArn", index + 1),
                    arn.as_str().into(),
                ));
            }
            if let Some(assertion) = &context.context_assertion {
                payload.push((
                    format!("ProvidedContexts.member.{}.ContextAssertion", index + 1),
                    assertion.as_str().into(),
                ));
            }
        }
        Ok(form_request("AssumeRole", payload))
    }
}

/// `AssumeRoleWithWebIdentityRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AssumeRoleWithWebIdentityRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `RoleArn` (required).
    pub role_arn: Option<String>,
    /// `RoleSessionName` (required).
    pub role_session_name: Option<String>,
    /// `WebIdentityToken` (required).
    pub web_identity_token: Option<String>,
    /// `ProviderId`.
    pub provider_id: Option<String>,
    /// `PolicyArns`.
    pub policy_arns: Option<Vec<PolicyDescriptorType>>,
    /// `Policy`.
    pub policy: Option<String>,
    /// `DurationSeconds`.
    pub duration_seconds: Option<i64>,
}

impl Input for AssumeRoleWithWebIdentityRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        const CLASS: &str = "AsyncAws\\Core\\Sts\\Input\\AssumeRoleWithWebIdentityRequest";
        let mut payload = Vec::new();
        let role_arn = self
            .role_arn
            .as_deref()
            .ok_or_else(|| missing("RoleArn", CLASS))?;
        payload.push(("RoleArn".to_owned(), role_arn.into()));
        let session = self
            .role_session_name
            .as_deref()
            .ok_or_else(|| missing("RoleSessionName", CLASS))?;
        payload.push(("RoleSessionName".to_owned(), session.into()));
        let token = self
            .web_identity_token
            .as_deref()
            .ok_or_else(|| missing("WebIdentityToken", CLASS))?;
        payload.push(("WebIdentityToken".to_owned(), token.into()));
        if let Some(provider) = &self.provider_id {
            payload.push(("ProviderId".to_owned(), provider.as_str().into()));
        }
        policy_arns(&mut payload, self.policy_arns.as_ref());
        if let Some(policy) = &self.policy {
            payload.push(("Policy".to_owned(), policy.as_str().into()));
        }
        if let Some(duration) = self.duration_seconds {
            payload.push(("DurationSeconds".to_owned(), Value::Int(duration)));
        }
        Ok(form_request("AssumeRoleWithWebIdentity", payload))
    }
}

/// `GetCallerIdentityRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetCallerIdentityRequest {
    /// `@region`.
    pub region: Option<String>,
}

impl Input for GetCallerIdentityRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        Ok(form_request("GetCallerIdentity", Vec::new()))
    }
}

/// `Credentials` (STS value object): temporary keys and when they expire.
#[derive(Debug, Clone, PartialEq)]
pub struct StsCredentials {
    access_key_id: String,
    secret_access_key: String,
    session_token: String,
    expiration: DateTimeImmutable,
}

impl StsCredentials {
    /// `new Credentials([...])`.
    pub fn new(
        access_key_id: impl Into<String>,
        secret_access_key: impl Into<String>,
        session_token: impl Into<String>,
        expiration: DateTimeImmutable,
    ) -> Self {
        Self {
            access_key_id: access_key_id.into(),
            secret_access_key: secret_access_key.into(),
            session_token: session_token.into(),
            expiration,
        }
    }

    /// `getAccessKeyId()`.
    #[must_use]
    pub fn get_access_key_id(&self) -> &str {
        &self.access_key_id
    }

    /// `getSecretAccessKey()`.
    #[must_use]
    pub fn get_secret_access_key(&self) -> &str {
        &self.secret_access_key
    }

    /// `getSessionToken()`.
    #[must_use]
    pub fn get_session_token(&self) -> &str {
        &self.session_token
    }

    /// `getExpiration()`.
    #[must_use]
    pub const fn get_expiration(&self) -> &DateTimeImmutable {
        &self.expiration
    }
}

/// `AssumedRoleUser`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssumedRoleUser {
    /// `AssumedRoleId`.
    pub assumed_role_id: String,
    /// `Arn`.
    pub arn: String,
}

fn parse_credentials(element: &xml::Element<'_>) -> Result<Option<StsCredentials>> {
    if element.count() == 0 {
        return Ok(None);
    }
    let expiration = DateTimeImmutable::new(&element.child("Expiration").text(), None)
        .map_err(|error| Error::runtime(error.to_string()))?;
    Ok(Some(StsCredentials::new(
        element.child("AccessKeyId").text(),
        element.child("SecretAccessKey").text(),
        element.child("SessionToken").text(),
        expiration,
    )))
}

fn parse_assumed_role_user(element: &xml::Element<'_>) -> Option<AssumedRoleUser> {
    (element.count() > 0).then(|| AssumedRoleUser {
        assumed_role_id: element.child("AssumedRoleId").text(),
        arn: element.child("Arn").text(),
    })
}

/// `(null !== $v = $data->Name[0]) ? (string) $v : null`.
fn optional_text(element: &xml::Element<'_>, name: &str) -> Option<String> {
    let child = element.child(name);
    child.exists().then(|| child.text())
}

/// `(int) (string) $v` of an optional element.
fn optional_int(element: &xml::Element<'_>, name: &str) -> Option<i64> {
    optional_text(element, name).map(|text| ops::to_int(&Value::from(text.as_str())))
}

fn parse_xml(response: &Response) -> Result<Document> {
    let content = response.get_content()?;
    xml::parse(content.as_bytes()).map_err(Error::runtime)
}

/// The fields of `AssumeRoleResponse`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AssumeRoleData {
    /// `Credentials`.
    pub credentials: Option<StsCredentials>,
    /// `AssumedRoleUser`.
    pub assumed_role_user: Option<AssumedRoleUser>,
    /// `PackedPolicySize`.
    pub packed_policy_size: Option<i64>,
    /// `SourceIdentity`.
    pub source_identity: Option<String>,
}

/// `AssumeRoleResponse`.
#[derive(Debug)]
pub struct AssumeRoleResponse(LazyResult<AssumeRoleData>);

impl AssumeRoleResponse {
    fn data(&self) -> Result<&AssumeRoleData> {
        self.0.data(|response| {
            let document = parse_xml(response)?;
            let data = xml::Element::root(&document).child("AssumeRoleResult");
            Ok(AssumeRoleData {
                credentials: parse_credentials(&data.child("Credentials"))?,
                assumed_role_user: parse_assumed_role_user(&data.child("AssumedRoleUser")),
                packed_policy_size: optional_int(&data, "PackedPolicySize"),
                source_identity: optional_text(&data, "SourceIdentity"),
            })
        })
    }

    /// The `Result` part.
    #[must_use]
    pub const fn base(&self) -> &ResultBase {
        self.0.base()
    }

    /// `getAssumedRoleUser()`.
    pub fn get_assumed_role_user(&self) -> Result<Option<AssumedRoleUser>> {
        Ok(self.data()?.assumed_role_user.clone())
    }

    /// `getCredentials()`.
    pub fn get_credentials(&self) -> Result<Option<StsCredentials>> {
        Ok(self.data()?.credentials.clone())
    }

    /// `getPackedPolicySize()`.
    pub fn get_packed_policy_size(&self) -> Result<Option<i64>> {
        Ok(self.data()?.packed_policy_size)
    }

    /// `getSourceIdentity()`.
    pub fn get_source_identity(&self) -> Result<Option<String>> {
        Ok(self.data()?.source_identity.clone())
    }
}

impl MockableResult for AssumeRoleResponse {
    type Data = AssumeRoleData;

    const CLASS: &'static str = "AsyncAws\\Core\\Sts\\Result\\AssumeRoleResponse";

    fn from_lazy(lazy: LazyResult<Self::Data>) -> Self {
        Self(lazy)
    }
}

/// The fields of `AssumeRoleWithWebIdentityResponse`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AssumeRoleWithWebIdentityData {
    /// `Credentials`.
    pub credentials: Option<StsCredentials>,
    /// `SubjectFromWebIdentityToken`.
    pub subject_from_web_identity_token: Option<String>,
    /// `AssumedRoleUser`.
    pub assumed_role_user: Option<AssumedRoleUser>,
    /// `PackedPolicySize`.
    pub packed_policy_size: Option<i64>,
    /// `Provider`.
    pub provider: Option<String>,
    /// `Audience`.
    pub audience: Option<String>,
    /// `SourceIdentity`.
    pub source_identity: Option<String>,
}

/// `AssumeRoleWithWebIdentityResponse`.
#[derive(Debug)]
pub struct AssumeRoleWithWebIdentityResponse(LazyResult<AssumeRoleWithWebIdentityData>);

impl AssumeRoleWithWebIdentityResponse {
    fn data(&self) -> Result<&AssumeRoleWithWebIdentityData> {
        self.0.data(|response| {
            let document = parse_xml(response)?;
            let data = xml::Element::root(&document).child("AssumeRoleWithWebIdentityResult");
            Ok(AssumeRoleWithWebIdentityData {
                credentials: parse_credentials(&data.child("Credentials"))?,
                subject_from_web_identity_token: optional_text(
                    &data,
                    "SubjectFromWebIdentityToken",
                ),
                assumed_role_user: parse_assumed_role_user(&data.child("AssumedRoleUser")),
                packed_policy_size: optional_int(&data, "PackedPolicySize"),
                provider: optional_text(&data, "Provider"),
                audience: optional_text(&data, "Audience"),
                source_identity: optional_text(&data, "SourceIdentity"),
            })
        })
    }

    /// The `Result` part.
    #[must_use]
    pub const fn base(&self) -> &ResultBase {
        self.0.base()
    }

    /// `getAssumedRoleUser()`.
    pub fn get_assumed_role_user(&self) -> Result<Option<AssumedRoleUser>> {
        Ok(self.data()?.assumed_role_user.clone())
    }

    /// `getAudience()`.
    pub fn get_audience(&self) -> Result<Option<String>> {
        Ok(self.data()?.audience.clone())
    }

    /// `getCredentials()`.
    pub fn get_credentials(&self) -> Result<Option<StsCredentials>> {
        Ok(self.data()?.credentials.clone())
    }

    /// `getPackedPolicySize()`.
    pub fn get_packed_policy_size(&self) -> Result<Option<i64>> {
        Ok(self.data()?.packed_policy_size)
    }

    /// `getProvider()`.
    pub fn get_provider(&self) -> Result<Option<String>> {
        Ok(self.data()?.provider.clone())
    }

    /// `getSourceIdentity()`.
    pub fn get_source_identity(&self) -> Result<Option<String>> {
        Ok(self.data()?.source_identity.clone())
    }

    /// `getSubjectFromWebIdentityToken()`.
    pub fn get_subject_from_web_identity_token(&self) -> Result<Option<String>> {
        Ok(self.data()?.subject_from_web_identity_token.clone())
    }
}

impl MockableResult for AssumeRoleWithWebIdentityResponse {
    type Data = AssumeRoleWithWebIdentityData;

    const CLASS: &'static str = "AsyncAws\\Core\\Sts\\Result\\AssumeRoleWithWebIdentityResponse";

    fn from_lazy(lazy: LazyResult<Self::Data>) -> Self {
        Self(lazy)
    }
}

/// The fields of `GetCallerIdentityResponse`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetCallerIdentityData {
    /// `UserId`.
    pub user_id: Option<String>,
    /// `Account`.
    pub account: Option<String>,
    /// `Arn`.
    pub arn: Option<String>,
}

/// `GetCallerIdentityResponse`.
#[derive(Debug)]
pub struct GetCallerIdentityResponse(LazyResult<GetCallerIdentityData>);

impl GetCallerIdentityResponse {
    fn data(&self) -> Result<&GetCallerIdentityData> {
        self.0.data(|response| {
            let document = parse_xml(response)?;
            let data = xml::Element::root(&document).child("GetCallerIdentityResult");
            Ok(GetCallerIdentityData {
                user_id: optional_text(&data, "UserId"),
                account: optional_text(&data, "Account"),
                arn: optional_text(&data, "Arn"),
            })
        })
    }

    /// The `Result` part.
    #[must_use]
    pub const fn base(&self) -> &ResultBase {
        self.0.base()
    }

    /// `getAccount()`.
    pub fn get_account(&self) -> Result<Option<String>> {
        Ok(self.data()?.account.clone())
    }

    /// `getArn()`.
    pub fn get_arn(&self) -> Result<Option<String>> {
        Ok(self.data()?.arn.clone())
    }

    /// `getUserId()`.
    pub fn get_user_id(&self) -> Result<Option<String>> {
        Ok(self.data()?.user_id.clone())
    }
}

impl MockableResult for GetCallerIdentityResponse {
    type Data = GetCallerIdentityData;

    const CLASS: &'static str = "AsyncAws\\Core\\Sts\\Result\\GetCallerIdentityResponse";

    fn from_lazy(lazy: LazyResult<Self::Data>) -> Self {
        Self(lazy)
    }
}

/// The STS endpoints.
struct StsDefinition;

impl ApiDefinition for StsDefinition {
    fn class(&self) -> &'static str {
        "AsyncAws\\Core\\Sts\\StsClient"
    }

    fn service_code(&self) -> &'static str {
        "sts"
    }

    fn get_aws_error_factory(&self) -> Shared<dyn AwsErrorFactoryInterface> {
        Shared::new(XmlAwsErrorFactory)
    }

    fn get_endpoint_metadata(&self, region: Option<&str>) -> Result<EndpointMetadata> {
        let metadata = |endpoint: String, sign_region: &str| EndpointMetadata {
            endpoint,
            sign_region: sign_region.to_owned(),
            sign_service: "sts".to_owned(),
            sign_versions: vec!["v4".to_owned()],
        };
        let Some(region) = region else {
            return Ok(metadata(
                "https://sts.amazonaws.com".to_owned(),
                "us-east-1",
            ));
        };
        Ok(match region {
            "cn-north-1" | "cn-northwest-1" => {
                metadata(format!("https://sts.{region}.amazonaws.com.cn"), region)
            }
            "eusc-de-east-1" => {
                metadata("https://sts.eusc-de-east-1.amazonaws.eu".to_owned(), region)
            }
            "us-east-1-fips" | "us-east-2-fips" | "us-west-1-fips" | "us-west-2-fips" => {
                let sign_region = region.trim_end_matches("-fips");
                metadata(
                    format!("https://sts-fips.{sign_region}.amazonaws.com"),
                    sign_region,
                )
            }
            "us-gov-east-1-fips" | "us-gov-west-1-fips" => {
                let sign_region = region.trim_end_matches("-fips");
                metadata(
                    format!("https://sts.{sign_region}.amazonaws.com"),
                    sign_region,
                )
            }
            "eu-isoe-west-1" => metadata(
                "https://sts.eu-isoe-west-1.cloud.adc-e.uk".to_owned(),
                region,
            ),
            "us-iso-east-1" | "us-iso-west-1" => {
                metadata(format!("https://sts.{region}.c2s.ic.gov"), region)
            }
            "us-isob-east-1" | "us-isob-west-1" => {
                metadata(format!("https://sts.{region}.sc2s.sgov.gov"), region)
            }
            "us-isof-east-1" | "us-isof-south-1" => {
                metadata(format!("https://sts.{region}.csp.hci.ic.gov"), region)
            }
            _ => metadata(format!("https://sts.{region}.amazonaws.com"), region),
        })
    }
}

/// `StsClient`.
pub struct StsClient {
    api: AbstractApi,
}

impl ServiceClient for StsClient {
    fn create(
        configuration: Configuration,
        credential_provider: Option<Box<dyn CredentialProvider>>,
        http_client: Option<SharedHttpClient>,
        logger: Option<SharedLogger>,
    ) -> Result<Self> {
        Self::new(configuration, credential_provider, http_client, logger)
    }
}

impl StsClient {
    /// `new StsClient($configuration, $credentialProvider, $httpClient,
    /// $logger)`.
    pub fn new(
        configuration: Configuration,
        credential_provider: Option<Box<dyn CredentialProvider>>,
        http_client: Option<SharedHttpClient>,
        logger: Option<SharedLogger>,
    ) -> Result<Self> {
        Ok(Self {
            api: AbstractApi::new(
                configuration,
                credential_provider,
                http_client,
                logger,
                Box::new(StsDefinition),
            )?,
        })
    }

    /// The `AbstractApi` part.
    #[must_use]
    pub const fn api(&self) -> &AbstractApi {
        &self.api
    }

    fn send(
        &self,
        input: &dyn Input,
        operation: &str,
        mapping: Vec<(&'static str, HttpExceptionClass)>,
    ) -> Result<Response> {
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

    /// `assumeRole($input)`.
    pub fn assume_role(&self, input: &AssumeRoleRequest) -> Result<AssumeRoleResponse> {
        let response = self.send(
            input,
            "AssumeRole",
            vec![
                ("ExpiredTokenException", EXPIRED_TOKEN),
                ("MalformedPolicyDocument", MALFORMED_POLICY_DOCUMENT),
                ("PackedPolicyTooLarge", PACKED_POLICY_TOO_LARGE),
                ("RegionDisabledException", REGION_DISABLED),
            ],
        )?;
        Ok(AssumeRoleResponse(LazyResult::new(response)))
    }

    /// `assumeRoleWithWebIdentity($input)`.
    pub fn assume_role_with_web_identity(
        &self,
        input: &AssumeRoleWithWebIdentityRequest,
    ) -> Result<AssumeRoleWithWebIdentityResponse> {
        let response = self.send(
            input,
            "AssumeRoleWithWebIdentity",
            vec![
                ("ExpiredTokenException", EXPIRED_TOKEN),
                ("IDPCommunicationError", IDP_COMMUNICATION_ERROR),
                ("IDPRejectedClaim", IDP_REJECTED_CLAIM),
                ("InvalidIdentityToken", INVALID_IDENTITY_TOKEN),
                ("MalformedPolicyDocument", MALFORMED_POLICY_DOCUMENT),
                ("PackedPolicyTooLarge", PACKED_POLICY_TOO_LARGE),
                ("RegionDisabledException", REGION_DISABLED),
            ],
        )?;
        Ok(AssumeRoleWithWebIdentityResponse(LazyResult::new(response)))
    }

    /// `getCallerIdentity($input)`.
    pub fn get_caller_identity(
        &self,
        input: &GetCallerIdentityRequest,
    ) -> Result<GetCallerIdentityResponse> {
        let response = self.send(input, "GetCallerIdentity", Vec::new())?;
        Ok(GetCallerIdentityResponse(LazyResult::new(response)))
    }
}
