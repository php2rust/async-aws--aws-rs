//! `DynamoDbClient`: the Amazon `DynamoDB` operations Symfony's `DynamoDB`
//! lock store uses.
//!
//! Endpoint discovery is not ported (see `async-aws-core`'s
//! `abstract_api`): with `endpointDiscoveryEnabled` off, the default, PHP
//! does not use it either.
//!
//! Upstream: async-aws/dynamo-db src/DynamoDbClient.php

use async_aws_core::abstract_api::{AbstractApi, ApiDefinition, EndpointMetadata};
use async_aws_core::aws_error::{AwsErrorFactoryInterface, JsonRpcAwsErrorFactory};
use async_aws_core::configuration::{Configuration, DEFAULT_REGION};
use async_aws_core::credentials::CredentialProvider;
use async_aws_core::exception::{HttpExceptionClass, Result};
use async_aws_core::input::Input;
use async_aws_core::request_context::RequestContext;
use async_aws_core::response::Response;
use async_aws_core::result::{LazyResult, MockableResult as _};
use async_aws_core::{Shared, SharedHttpClient, SharedLogger};

use crate::exception::{
    CONDITIONAL_CHECK_FAILED, INTERNAL_SERVER_ERROR, ITEM_COLLECTION_SIZE_LIMIT_EXCEEDED,
    LIMIT_EXCEEDED, PROVISIONED_THROUGHPUT_EXCEEDED, REPLICATED_WRITE_CONFLICT,
    REQUEST_LIMIT_EXCEEDED, RESOURCE_IN_USE, RESOURCE_NOT_FOUND, THROTTLING, TRANSACTION_CONFLICT,
};
use crate::input::{
    CreateTableInput, DeleteItemInput, DescribeTableInput, GetItemInput, PutItemInput,
};
use crate::result::{
    CreateTableOutput, DeleteItemOutput, DescribeTableOutput, GetItemOutput, PutItemOutput,
    TableExistsWaiter,
};

/// An operation's exception mapping: AWS error code => class.
type Mapping = Vec<(&'static str, HttpExceptionClass)>;

/// The exception mapping of `PutItem` and `DeleteItem`.
fn item_write_mapping() -> Mapping {
    vec![
        ("ConditionalCheckFailedException", CONDITIONAL_CHECK_FAILED),
        ("InternalServerError", INTERNAL_SERVER_ERROR),
        (
            "ItemCollectionSizeLimitExceededException",
            ITEM_COLLECTION_SIZE_LIMIT_EXCEEDED,
        ),
        (
            "ProvisionedThroughputExceededException",
            PROVISIONED_THROUGHPUT_EXCEEDED,
        ),
        (
            "ReplicatedWriteConflictException",
            REPLICATED_WRITE_CONFLICT,
        ),
        ("RequestLimitExceeded", REQUEST_LIMIT_EXCEEDED),
        ("ResourceNotFoundException", RESOURCE_NOT_FOUND),
        ("ThrottlingException", THROTTLING),
        ("TransactionConflictException", TRANSACTION_CONFLICT),
    ]
}

/// The `DynamoDB` endpoints and error format.
pub struct DynamoDbDefinition;

impl ApiDefinition for DynamoDbDefinition {
    fn class(&self) -> &'static str {
        "AsyncAws\\DynamoDb\\DynamoDbClient"
    }

    fn service_code(&self) -> &'static str {
        "dynamodb"
    }

    fn get_aws_error_factory(&self) -> Shared<dyn AwsErrorFactoryInterface> {
        Shared::new(JsonRpcAwsErrorFactory)
    }

    fn get_endpoint_metadata(&self, region: Option<&str>) -> Result<EndpointMetadata> {
        let region = region.unwrap_or(DEFAULT_REGION);
        let (endpoint, sign_region) = match region {
            "cn-north-1" | "cn-northwest-1" => (
                format!("https://dynamodb.{region}.amazonaws.com.cn"),
                region,
            ),
            "eusc-de-east-1" => (
                "https://dynamodb.eusc-de-east-1.amazonaws.eu".to_owned(),
                "eusc-de-east-1",
            ),
            "local" => ("http://localhost:8000".to_owned(), "us-east-1"),
            "ca-central-1-fips" => (
                "https://dynamodb-fips.ca-central-1.amazonaws.com".to_owned(),
                "ca-central-1",
            ),
            "ca-west-1-fips" => (
                "https://dynamodb-fips.ca-west-1.amazonaws.com".to_owned(),
                "ca-west-1",
            ),
            "us-east-1-fips" => (
                "https://dynamodb-fips.us-east-1.amazonaws.com".to_owned(),
                "us-east-1",
            ),
            "us-east-2-fips" => (
                "https://dynamodb-fips.us-east-2.amazonaws.com".to_owned(),
                "us-east-2",
            ),
            "us-west-1-fips" => (
                "https://dynamodb-fips.us-west-1.amazonaws.com".to_owned(),
                "us-west-1",
            ),
            "us-west-2-fips" => (
                "https://dynamodb-fips.us-west-2.amazonaws.com".to_owned(),
                "us-west-2",
            ),
            "us-gov-east-1-fips" => (
                "https://dynamodb-fips.us-gov-east-1.amazonaws.com".to_owned(),
                "us-gov-east-1",
            ),
            "us-gov-west-1-fips" => (
                "https://dynamodb-fips.us-gov-west-1.amazonaws.com".to_owned(),
                "us-gov-west-1",
            ),
            "eu-isoe-west-1" => (
                "https://dynamodb.eu-isoe-west-1.cloud.adc-e.uk".to_owned(),
                "eu-isoe-west-1",
            ),
            "us-iso-east-1" | "us-iso-west-1" => {
                (format!("https://dynamodb.{region}.c2s.ic.gov"), region)
            }
            "us-isob-east-1" | "us-isob-west-1" => {
                (format!("https://dynamodb.{region}.sc2s.sgov.gov"), region)
            }
            "us-isof-east-1" | "us-isof-south-1" => {
                (format!("https://dynamodb.{region}.csp.hci.ic.gov"), region)
            }
            _ => (format!("https://dynamodb.{region}.amazonaws.com"), region),
        };
        Ok(EndpointMetadata {
            endpoint,
            sign_region: sign_region.to_owned(),
            sign_service: "dynamodb".to_owned(),
            sign_versions: vec!["v4".to_owned()],
        })
    }
}

/// `DynamoDbClient`. Clones share the client, as PHP passes it by handle.
#[derive(Clone)]
pub struct DynamoDbClient {
    api: Shared<AbstractApi>,
}

impl DynamoDbClient {
    /// `new DynamoDbClient($configuration, $credentialProvider,
    /// $httpClient, $logger)`.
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
                Box::new(DynamoDbDefinition),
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
                uses_endpoint_discovery: true,
                ..RequestContext::default()
            }),
        )
    }

    /// `createTable($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn create_table(&self, input: &CreateTableInput) -> Result<CreateTableOutput> {
        let response = self.send(
            input,
            "CreateTable",
            vec![
                ("InternalServerError", INTERNAL_SERVER_ERROR),
                ("LimitExceededException", LIMIT_EXCEEDED),
                ("ResourceInUseException", RESOURCE_IN_USE),
            ],
        )?;
        Ok(CreateTableOutput::from_lazy(LazyResult::new(response)))
    }

    /// `deleteItem($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn delete_item(&self, input: &DeleteItemInput) -> Result<DeleteItemOutput> {
        let response = self.send(input, "DeleteItem", item_write_mapping())?;
        Ok(DeleteItemOutput::from_lazy(LazyResult::new(response)))
    }

    /// The response of `describeTable()`, which `tableExists()` and its
    /// waiter read too.
    pub(crate) fn describe_table_response(&self, input: &DescribeTableInput) -> Result<Response> {
        self.send(
            input,
            "DescribeTable",
            vec![
                ("InternalServerError", INTERNAL_SERVER_ERROR),
                ("ResourceNotFoundException", RESOURCE_NOT_FOUND),
            ],
        )
    }

    /// `describeTable($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn describe_table(&self, input: &DescribeTableInput) -> Result<DescribeTableOutput> {
        let response = self.describe_table_response(input)?;
        Ok(DescribeTableOutput::from_lazy(LazyResult::new(response)))
    }

    /// `getItem($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn get_item(&self, input: &GetItemInput) -> Result<GetItemOutput> {
        let response = self.send(
            input,
            "GetItem",
            vec![
                ("InternalServerError", INTERNAL_SERVER_ERROR),
                (
                    "ProvisionedThroughputExceededException",
                    PROVISIONED_THROUGHPUT_EXCEEDED,
                ),
                ("RequestLimitExceeded", REQUEST_LIMIT_EXCEEDED),
                ("ResourceNotFoundException", RESOURCE_NOT_FOUND),
                ("ThrottlingException", THROTTLING),
            ],
        )?;
        Ok(GetItemOutput::from_lazy(LazyResult::new(response)))
    }

    /// `putItem($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn put_item(&self, input: &PutItemInput) -> Result<PutItemOutput> {
        let response = self.send(input, "PutItem", item_write_mapping())?;
        Ok(PutItemOutput::from_lazy(LazyResult::new(response)))
    }

    /// `tableExists($input)`: a waiter on `DescribeTable`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn table_exists(&self, input: &DescribeTableInput) -> Result<TableExistsWaiter> {
        let response = self.describe_table_response(input)?;
        Ok(TableExistsWaiter::new(
            response,
            self.clone(),
            input.clone(),
        ))
    }
}
