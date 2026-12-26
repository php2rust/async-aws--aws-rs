//! `DynamoDbClient`: the operations of Amazon `DynamoDB`.
//!
//! Upstream: async-aws/dynamo-db src/DynamoDbClient.php

use php2rs_async_aws_core::abstract_api::{
    AbstractApi, ApiDefinition, EndpointMetadata, Endpoints,
};
use php2rs_async_aws_core::aws_client_factory::ServiceClient;
use php2rs_async_aws_core::aws_error::{AwsErrorFactoryInterface, JsonRpcAwsErrorFactory};
use php2rs_async_aws_core::configuration::{Configuration, DEFAULT_REGION};
use php2rs_async_aws_core::credentials::CredentialProvider;
use php2rs_async_aws_core::endpoint_discovery::EndpointInterface;
use php2rs_async_aws_core::exception::{HttpExceptionClass, Result};
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::request_context::RequestContext;
use php2rs_async_aws_core::response::Response;
use php2rs_async_aws_core::result::{LazyResult, MockableResult as _};
use php2rs_async_aws_core::{Shared, SharedHttpClient, SharedLogger};

use crate::exception::{
    CONDITIONAL_CHECK_FAILED, DUPLICATE_ITEM, IDEMPOTENT_PARAMETER_MISMATCH, INTERNAL_SERVER_ERROR,
    ITEM_COLLECTION_SIZE_LIMIT_EXCEEDED, LIMIT_EXCEEDED, PROVISIONED_THROUGHPUT_EXCEEDED,
    REPLICATED_WRITE_CONFLICT, REQUEST_LIMIT_EXCEEDED, RESOURCE_IN_USE, RESOURCE_NOT_FOUND,
    THROTTLING, TRANSACTION_CANCELED, TRANSACTION_CONFLICT, TRANSACTION_IN_PROGRESS,
};
use crate::input::{
    BatchGetItemInput, BatchWriteItemInput, CreateTableInput, DeleteItemInput, DeleteTableInput,
    DescribeEndpointsRequest, DescribeTableInput, ExecuteStatementInput, GetItemInput,
    ListTablesInput, PutItemInput, QueryInput, ScanInput, TransactWriteItemsInput, UpdateItemInput,
    UpdateTableInput, UpdateTimeToLiveInput,
};
use crate::result::{
    BatchGetItemOutput, BatchWriteItemOutput, CreateTableOutput, DeleteItemOutput,
    DeleteTableOutput, DescribeEndpointsResponse, DescribeTableOutput, ExecuteStatementOutput,
    GetItemOutput, ListTablesOutput, PutItemOutput, QueryOutput, ScanOutput, TableExistsWaiter,
    TableNotExistsWaiter, TransactWriteItemsOutput, UpdateItemOutput, UpdateTableOutput,
    UpdateTimeToLiveOutput,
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

    fn discover_endpoints(&self, api: &AbstractApi, region: Option<&str>) -> Result<Endpoints> {
        // `$this->describeEndpoints()`: the client holds the definition.
        let input = DescribeEndpointsRequest {
            region: region.map(str::to_owned),
        };
        let context = RequestContext {
            operation: Some("DescribeEndpoints".to_owned()),
            region: region.map(str::to_owned),
            ..RequestContext::default()
        };
        let response = api.get_response(input.request()?, Some(context))?;
        let endpoints = DescribeEndpointsResponse::from_response(response).get_endpoints()?;
        Ok(endpoints
            .into_iter()
            .map(|endpoint| Box::new(endpoint) as Box<dyn EndpointInterface>)
            .collect())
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

impl ServiceClient for DynamoDbClient {
    fn create(
        configuration: Configuration,
        credential_provider: Option<Box<dyn CredentialProvider>>,
        http_client: Option<SharedHttpClient>,
        logger: Option<SharedLogger>,
    ) -> Result<Self> {
        Self::new(configuration, credential_provider, http_client, logger)
    }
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

    fn send(
        &self,
        input: &dyn Input,
        operation: &str,
        mapping: Mapping,
        uses_endpoint_discovery: bool,
    ) -> Result<Response> {
        self.api.get_response(
            input.request()?,
            Some(RequestContext {
                operation: Some(operation.to_owned()),
                region: input.get_region().map(str::to_owned),
                exception_mapping: mapping,
                uses_endpoint_discovery,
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
            true,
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
        let response = self.send(input, "DeleteItem", item_write_mapping(), true)?;
        Ok(DeleteItemOutput::from_lazy(LazyResult::new(response)))
    }

    /// The response of `describeTable()`, which `tableExists()` and its
    /// waiter read too.
    pub(crate) fn describe_table_response(
        &self,
        input: &DescribeTableInput,
        uses_endpoint_discovery: bool,
    ) -> Result<Response> {
        self.send(
            input,
            "DescribeTable",
            vec![
                ("InternalServerError", INTERNAL_SERVER_ERROR),
                ("ResourceNotFoundException", RESOURCE_NOT_FOUND),
            ],
            uses_endpoint_discovery,
        )
    }

    /// `describeTable($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn describe_table(&self, input: &DescribeTableInput) -> Result<DescribeTableOutput> {
        let response = self.describe_table_response(input, true)?;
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
            true,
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
        let response = self.send(input, "PutItem", item_write_mapping(), true)?;
        Ok(PutItemOutput::from_lazy(LazyResult::new(response)))
    }

    /// `tableExists($input)`: a waiter on `DescribeTable`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn table_exists(&self, input: &DescribeTableInput) -> Result<TableExistsWaiter> {
        let response = self.describe_table_response(input, false)?;
        Ok(TableExistsWaiter::new(
            response,
            self.clone(),
            input.clone(),
        ))
    }

    /// `tableNotExists($input)`: a waiter on `DescribeTable`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn table_not_exists(&self, input: &DescribeTableInput) -> Result<TableNotExistsWaiter> {
        let response = self.describe_table_response(input, false)?;
        Ok(TableNotExistsWaiter::new(
            response,
            self.clone(),
            input.clone(),
        ))
    }

    /// `batchGetItem($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn batch_get_item(&self, input: &BatchGetItemInput) -> Result<BatchGetItemOutput> {
        let response = self.send(
            input,
            "BatchGetItem",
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
            true,
        )?;
        Ok(BatchGetItemOutput::new(
            response,
            self.clone(),
            input.clone(),
        ))
    }

    /// `batchWriteItem($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn batch_write_item(&self, input: &BatchWriteItemInput) -> Result<BatchWriteItemOutput> {
        let response = self.send(
            input,
            "BatchWriteItem",
            vec![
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
            ],
            true,
        )?;
        Ok(BatchWriteItemOutput::from_response(response))
    }

    /// `deleteTable($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn delete_table(&self, input: &DeleteTableInput) -> Result<DeleteTableOutput> {
        let response = self.send(
            input,
            "DeleteTable",
            vec![
                ("InternalServerError", INTERNAL_SERVER_ERROR),
                ("LimitExceededException", LIMIT_EXCEEDED),
                ("ResourceInUseException", RESOURCE_IN_USE),
                ("ResourceNotFoundException", RESOURCE_NOT_FOUND),
            ],
            true,
        )?;
        Ok(DeleteTableOutput::from_response(response))
    }

    /// `describeEndpoints($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn describe_endpoints(
        &self,
        input: &DescribeEndpointsRequest,
    ) -> Result<DescribeEndpointsResponse> {
        let response = self.send(input, "DescribeEndpoints", vec![], false)?;
        Ok(DescribeEndpointsResponse::from_response(response))
    }

    /// `executeStatement($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn execute_statement(
        &self,
        input: &ExecuteStatementInput,
    ) -> Result<ExecuteStatementOutput> {
        let response = self.send(
            input,
            "ExecuteStatement",
            vec![
                ("ConditionalCheckFailedException", CONDITIONAL_CHECK_FAILED),
                ("DuplicateItemException", DUPLICATE_ITEM),
                ("InternalServerError", INTERNAL_SERVER_ERROR),
                (
                    "ItemCollectionSizeLimitExceededException",
                    ITEM_COLLECTION_SIZE_LIMIT_EXCEEDED,
                ),
                (
                    "ProvisionedThroughputExceededException",
                    PROVISIONED_THROUGHPUT_EXCEEDED,
                ),
                ("RequestLimitExceeded", REQUEST_LIMIT_EXCEEDED),
                ("ResourceNotFoundException", RESOURCE_NOT_FOUND),
                ("ThrottlingException", THROTTLING),
                ("TransactionConflictException", TRANSACTION_CONFLICT),
            ],
            false,
        )?;
        Ok(ExecuteStatementOutput::from_response(response))
    }

    /// `listTables($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn list_tables(&self, input: &ListTablesInput) -> Result<ListTablesOutput> {
        let response = self.send(
            input,
            "ListTables",
            vec![("InternalServerError", INTERNAL_SERVER_ERROR)],
            true,
        )?;
        Ok(ListTablesOutput::new(response, self.clone(), input.clone()))
    }

    /// `query($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn query(&self, input: &QueryInput) -> Result<QueryOutput> {
        let response = self.send(
            input,
            "Query",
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
            true,
        )?;
        Ok(QueryOutput::new(response, self.clone(), input.clone()))
    }

    /// `scan($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn scan(&self, input: &ScanInput) -> Result<ScanOutput> {
        let response = self.send(
            input,
            "Scan",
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
            true,
        )?;
        Ok(ScanOutput::new(response, self.clone(), input.clone()))
    }

    /// `transactWriteItems($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn transact_write_items(
        &self,
        input: &TransactWriteItemsInput,
    ) -> Result<TransactWriteItemsOutput> {
        let response = self.send(
            input,
            "TransactWriteItems",
            vec![
                (
                    "IdempotentParameterMismatchException",
                    IDEMPOTENT_PARAMETER_MISMATCH,
                ),
                ("InternalServerError", INTERNAL_SERVER_ERROR),
                (
                    "ProvisionedThroughputExceededException",
                    PROVISIONED_THROUGHPUT_EXCEEDED,
                ),
                ("RequestLimitExceeded", REQUEST_LIMIT_EXCEEDED),
                ("ResourceNotFoundException", RESOURCE_NOT_FOUND),
                ("ThrottlingException", THROTTLING),
                ("TransactionCanceledException", TRANSACTION_CANCELED),
                ("TransactionInProgressException", TRANSACTION_IN_PROGRESS),
            ],
            true,
        )?;
        Ok(TransactWriteItemsOutput::from_response(response))
    }

    /// `updateItem($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn update_item(&self, input: &UpdateItemInput) -> Result<UpdateItemOutput> {
        let response = self.send(
            input,
            "UpdateItem",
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
            ],
            true,
        )?;
        Ok(UpdateItemOutput::from_response(response))
    }

    /// `updateTable($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn update_table(&self, input: &UpdateTableInput) -> Result<UpdateTableOutput> {
        let response = self.send(
            input,
            "UpdateTable",
            vec![
                ("InternalServerError", INTERNAL_SERVER_ERROR),
                ("LimitExceededException", LIMIT_EXCEEDED),
                ("ResourceInUseException", RESOURCE_IN_USE),
                ("ResourceNotFoundException", RESOURCE_NOT_FOUND),
            ],
            true,
        )?;
        Ok(UpdateTableOutput::from_response(response))
    }

    /// `updateTimeToLive($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn update_time_to_live(
        &self,
        input: &UpdateTimeToLiveInput,
    ) -> Result<UpdateTimeToLiveOutput> {
        let response = self.send(
            input,
            "UpdateTimeToLive",
            vec![
                ("InternalServerError", INTERNAL_SERVER_ERROR),
                ("LimitExceededException", LIMIT_EXCEEDED),
                ("ResourceInUseException", RESOURCE_IN_USE),
                ("ResourceNotFoundException", RESOURCE_NOT_FOUND),
            ],
            true,
        )?;
        Ok(UpdateTimeToLiveOutput::from_response(response))
    }
}
