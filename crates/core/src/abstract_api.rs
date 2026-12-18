//! `AbstractApi`: the base of every service client. It builds the
//! endpoint, signs the request and sends it, and wraps the HTTP response.
//!
//! A service client holds an [`AbstractApi`] and gives it an
//! [`ApiDefinition`]: the methods a PHP client overrides (its endpoint
//! metadata and its error factory). Endpoint discovery, which only some
//! services use, is not ported: an operation always uses the configured
//! or regional endpoint.
//!
//! Upstream: async-aws/core src/AbstractApi.php

use std::collections::HashMap;
use std::sync::Mutex;

use php_value::{PhpArray, Value, json};
use psr_log::{ContextValue, NullLogger};

use crate::aws_error::{AwsErrorFactoryInterface, ChainAwsErrorFactory};
use crate::configuration::{
    Configuration, DEFAULT_REGION, OPTION_DEBUG, OPTION_ENDPOINT, OPTION_REGION,
};
use crate::credentials::{CacheProvider, ChainProvider, CredentialProvider};
use crate::exception::{Error, Result};
use crate::input::Input;
use crate::request::{Query, Request, build_http_query};
use crate::request_context::RequestContext;
use crate::response::Response;
use crate::signer::{Signer, SignerV4};
use crate::{Shared, SharedHttpClient, SharedLogger};

/// `getEndpointMetadata()`'s array.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndpointMetadata {
    /// `endpoint`.
    pub endpoint: String,
    /// `signRegion`.
    pub sign_region: String,
    /// `signService`.
    pub sign_service: String,
    /// `signVersions`.
    pub sign_versions: Vec<String>,
}

/// What a service client overrides of `AbstractApi`.
pub trait ApiDefinition: Send + Sync {
    /// `static::class`.
    fn class(&self) -> &'static str;

    /// `getServiceCode()`: the `%service%` of an endpoint template.
    fn service_code(&self) -> &'static str;

    /// `getEndpointMetadata($region)`.
    fn get_endpoint_metadata(&self, region: Option<&str>) -> Result<EndpointMetadata>;

    /// `getAwsErrorFactory()`.
    fn get_aws_error_factory(&self) -> Shared<dyn AwsErrorFactoryInterface> {
        Shared::new(ChainAwsErrorFactory::default())
    }

    /// `getSignerFactories()`: the signer of a signature version.
    fn create_signer(&self, version: &str, service: &str, region: &str) -> Option<Box<dyn Signer>> {
        (version == "v4").then(|| Box::new(SignerV4::new(service, region)) as Box<dyn Signer>)
    }
}

/// `filter_var($value, FILTER_VALIDATE_BOOLEAN)`.
fn validate_boolean(value: Option<&str>) -> bool {
    value.is_some_and(|value| {
        matches!(
            value.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "on" | "yes"
        )
    })
}

/// `AbstractApi`.
pub struct AbstractApi {
    http_client: SharedHttpClient,
    configuration: Configuration,
    credential_provider: Box<dyn CredentialProvider>,
    signers: Mutex<HashMap<String, Shared<dyn Signer>>>,
    logger: SharedLogger,
    aws_error_factory: Shared<dyn AwsErrorFactoryInterface>,
    definition: Box<dyn ApiDefinition>,
}

impl AbstractApi {
    /// `new Client($configuration, $credentialProvider, $httpClient,
    /// $logger)`: without a client, `HttpClient::create()` behind a
    /// `RetryableHttpClient` with the AWS retry strategy; without a
    /// provider, the default chain behind a cache.
    pub fn new(
        configuration: Configuration,
        credential_provider: Option<Box<dyn CredentialProvider>>,
        http_client: Option<SharedHttpClient>,
        logger: Option<SharedLogger>,
        definition: Box<dyn ApiDefinition>,
    ) -> Result<Self> {
        let logger = logger.unwrap_or_else(|| crate::shared_logger(NullLogger));
        let aws_error_factory = definition.get_aws_error_factory();
        let http_client = match http_client {
            Some(client) => client,
            None => crate::retrying_http_client(&logger, &aws_error_factory)?,
        };
        let credential_provider = match credential_provider {
            Some(provider) => provider,
            None => Box::new(CacheProvider::new(Box::new(
                ChainProvider::create_default_chain(
                    Some(http_client.clone()),
                    Some(logger.clone()),
                )?,
            ))),
        };
        Ok(Self {
            http_client,
            configuration,
            credential_provider,
            signers: Mutex::new(HashMap::new()),
            logger,
            aws_error_factory,
            definition,
        })
    }

    /// `getConfiguration()`.
    #[must_use]
    pub const fn get_configuration(&self) -> &Configuration {
        &self.configuration
    }

    /// The HTTP client.
    #[must_use]
    pub const fn http_client(&self) -> &SharedHttpClient {
        &self.http_client
    }

    /// `presign($input, $expires)`: the URL of the request, signed in its
    /// query.
    pub fn presign(
        &self,
        input: &dyn Input,
        expires: Option<php_date::DateTimeImmutable>,
    ) -> Result<String> {
        let mut request = input.request()?;
        let endpoint =
            self.get_endpoint(request.get_uri(), request.get_query(), input.get_region())?;
        request.set_endpoint(&endpoint)?;
        if let Some(credentials) = self
            .credential_provider
            .get_credentials(&self.configuration)?
        {
            let context = RequestContext {
                expiration_date: expires,
                ..RequestContext::default()
            };
            self.get_signer(input.get_region())?
                .presign(&mut request, &credentials, &context)?;
        }
        Ok(request.get_endpoint()?.to_owned())
    }

    /// `getResponse($request, $context)`: signs and sends the request.
    #[expect(
        clippy::literal_string_with_formatting_args,
        reason = "PSR-3 log message placeholders, filled from the context"
    )]
    pub fn get_response(
        &self,
        mut request: Request,
        context: Option<RequestContext>,
    ) -> Result<Response> {
        let context = context.unwrap_or_default();
        let endpoint =
            self.get_endpoint(request.get_uri(), request.get_query(), context.get_region())?;
        request.set_endpoint(&endpoint)?;
        if let Some(credentials) = self
            .credential_provider
            .get_credentials(&self.configuration)?
        {
            self.get_signer(context.get_region())?
                .sign(&mut request, &credentials, &context)?;
        }
        let length = request.get_body().length();
        if let Some(length) = length
            && !request.has_header("content-length")
        {
            request.set_header("Content-Length", length.to_string());
        }
        let body = request.get_body().stringify();
        let mut headers = PhpArray::new();
        for (name, value) in request.get_headers() {
            headers.insert(name.as_str(), value.as_str().into());
        }
        let mut options = PhpArray::new();
        options.insert("headers", Value::Array(headers.clone()));
        if length != Some(0) {
            options.insert("body", Value::String(body.clone().into()));
        }
        let method = request.get_method().to_owned();
        let endpoint = request.get_endpoint()?.to_owned();
        let response = self
            .http_client
            .request(&method, endpoint.as_bytes(), options)
            .map_err(Error::network)?;
        let debug = validate_boolean(self.configuration.value(OPTION_DEBUG));
        if debug {
            let headers = json::encode(&Value::Array(headers), 0, 512)
                .ok()
                .and_then(|encoded| encoded.json)
                .unwrap_or_default();
            let body = if length == Some(0) {
                ContextValue::Value(Value::Null)
            } else {
                ContextValue::Value(Value::String(body.into()))
            };
            self.logger.debug(
                "AsyncAws HTTP request sent: {method} {endpoint}",
                vec![
                    ("method".to_owned(), ContextValue::from(method)),
                    ("endpoint".to_owned(), ContextValue::from(endpoint)),
                    ("headers".to_owned(), ContextValue::from(headers)),
                    ("body".to_owned(), body),
                ],
            );
        }
        Ok(Response::new(
            response,
            self.http_client.clone(),
            self.logger.clone(),
            Some(self.aws_error_factory.clone()),
            debug,
            context.exception_mapping,
        ))
    }

    fn region<'a>(&'a self, region: Option<&'a str>) -> Option<&'a str> {
        region.or_else(|| {
            if self.configuration.default_option(OPTION_REGION) {
                None
            } else {
                self.configuration.value(OPTION_REGION)
            }
        })
    }

    /// `getEndpoint($uri, $query, $region)`.
    pub fn get_endpoint(&self, uri: &str, query: &Query, region: Option<&str>) -> Result<String> {
        let region = self.region(region);
        let mut endpoint = if self.configuration.default_option(OPTION_ENDPOINT) {
            self.definition.get_endpoint_metadata(region)?.endpoint
        } else {
            self.configuration
                .value(OPTION_ENDPOINT)
                .unwrap_or_default()
                .to_owned()
        };
        if endpoint.contains("%region%") || endpoint.contains("%service%") {
            let region = region
                .or_else(|| self.configuration.value(OPTION_REGION))
                .unwrap_or_default();
            endpoint = endpoint
                .replace("%region%", region)
                .replace("%service%", self.definition.service_code());
        }
        endpoint.push_str(uri);
        if query.is_empty() {
            return Ok(endpoint);
        }
        let separator = if endpoint.contains('?') { '&' } else { '?' };
        Ok(format!("{endpoint}{separator}{}", build_http_query(query)))
    }

    fn get_signer(&self, region: Option<&str>) -> Result<Shared<dyn Signer>> {
        let region = self.region(region);
        let key = region.unwrap_or_default().to_owned();
        let mut signers = self
            .signers
            .lock()
            .map_err(|_| Error::logic("The client is in use by a thread that panicked."))?;
        if let Some(signer) = signers.get(&key) {
            return Ok(signer.clone());
        }
        let metadata = if self.configuration.default_option(OPTION_ENDPOINT)
            || self.configuration.default_option(OPTION_REGION)
        {
            self.definition.get_endpoint_metadata(region)?
        } else {
            let mut metadata = self
                .definition
                .get_endpoint_metadata(Some(DEFAULT_REGION))?;
            region
                .unwrap_or_default()
                .clone_into(&mut metadata.sign_region);
            metadata
        };
        let signer = metadata.sign_versions.iter().find_map(|version| {
            self.definition
                .create_signer(version, &metadata.sign_service, &metadata.sign_region)
        });
        let Some(signer) = signer else {
            return Err(Error::invalid_argument(format!(
                "None of the signatures \"{}\" is implemented.",
                metadata.sign_versions.join(", ")
            )));
        };
        let signer: Shared<dyn Signer> = Shared::from(signer);
        signers.insert(key, signer.clone());
        drop(signers);
        Ok(signer)
    }
}
