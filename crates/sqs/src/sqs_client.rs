//! `SqsClient`: the Amazon SQS operations Symfony's Messenger transport
//! uses.
//!
//! Upstream: async-aws/sqs src/SqsClient.php

use php2rs_async_aws_core::abstract_api::{AbstractApi, ApiDefinition, EndpointMetadata};
use php2rs_async_aws_core::aws_client_factory::ServiceClient;
use php2rs_async_aws_core::aws_error::{AwsErrorFactoryInterface, JsonRpcAwsErrorFactory};
use php2rs_async_aws_core::configuration::{Configuration, DEFAULT_REGION};
use php2rs_async_aws_core::credentials::CredentialProvider;
use php2rs_async_aws_core::exception::{HttpExceptionClass, Result};
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::request_context::RequestContext;
use php2rs_async_aws_core::response::Response;
use php2rs_async_aws_core::result::{LazyResult, MockableResult as _, ResultBase};
use php2rs_async_aws_core::{Shared, SharedHttpClient, SharedLogger};

use crate::exception::{
    BATCH_ENTRY_IDS_NOT_DISTINCT, BATCH_REQUEST_TOO_LONG, EMPTY_BATCH_REQUEST, INVALID_ADDRESS,
    INVALID_ATTRIBUTE_NAME, INVALID_ATTRIBUTE_VALUE, INVALID_BATCH_ENTRY_ID, INVALID_ID_FORMAT,
    INVALID_MESSAGE_CONTENTS, INVALID_SECURITY, KMS_ACCESS_DENIED, KMS_DISABLED,
    KMS_INVALID_KEY_USAGE, KMS_INVALID_STATE, KMS_NOT_FOUND, KMS_OPT_IN_REQUIRED, KMS_THROTTLED,
    MESSAGE_NOT_INFLIGHT, OVER_LIMIT, PURGE_QUEUE_IN_PROGRESS, QUEUE_DELETED_RECENTLY,
    QUEUE_DOES_NOT_EXIST, QUEUE_NAME_EXISTS, RECEIPT_HANDLE_IS_INVALID, REQUEST_THROTTLED,
    RESOURCE_NOT_FOUND, TOO_MANY_ENTRIES_IN_BATCH_REQUEST, UNSUPPORTED_OPERATION,
};
use crate::input::{
    AddPermissionRequest, CancelMessageMoveTaskRequest, ChangeMessageVisibilityBatchRequest,
    ChangeMessageVisibilityRequest, CreateQueueRequest, DeleteMessageBatchRequest,
    DeleteMessageRequest, DeleteQueueRequest, GetQueueAttributesRequest, GetQueueUrlRequest,
    ListDeadLetterSourceQueuesRequest, ListMessageMoveTasksRequest, ListQueuesRequest,
    PurgeQueueRequest, ReceiveMessageRequest, SendMessageBatchRequest, SendMessageRequest,
    StartMessageMoveTaskRequest,
};
use crate::result::{
    CancelMessageMoveTaskResult, ChangeMessageVisibilityBatchResult, CreateQueueResult,
    DeleteMessageBatchResult, GetQueueAttributesResult, GetQueueUrlResult,
    ListDeadLetterSourceQueuesResult, ListMessageMoveTasksResult, ListQueuesResult,
    QueueExistsWaiter, ReceiveMessageResult, SendMessageBatchResult, SendMessageResult,
    StartMessageMoveTaskResult,
};

/// An operation's exception mapping: AWS error code => class.
type Mapping = Vec<(&'static str, HttpExceptionClass)>;

/// The KMS errors of `ReceiveMessage` and `SendMessage`.
const KMS: [(&str, HttpExceptionClass); 7] = [
    ("KmsAccessDenied", KMS_ACCESS_DENIED),
    ("KmsDisabled", KMS_DISABLED),
    ("KmsInvalidKeyUsage", KMS_INVALID_KEY_USAGE),
    ("KmsInvalidState", KMS_INVALID_STATE),
    ("KmsNotFound", KMS_NOT_FOUND),
    ("KmsOptInRequired", KMS_OPT_IN_REQUIRED),
    ("KmsThrottled", KMS_THROTTLED),
];

/// The SQS endpoints and error format.
struct SqsDefinition;

impl ApiDefinition for SqsDefinition {
    fn class(&self) -> &'static str {
        "AsyncAws\\Sqs\\SqsClient"
    }

    fn service_code(&self) -> &'static str {
        "sqs"
    }

    fn get_aws_error_factory(&self) -> Shared<dyn AwsErrorFactoryInterface> {
        Shared::new(JsonRpcAwsErrorFactory)
    }

    fn get_endpoint_metadata(&self, region: Option<&str>) -> Result<EndpointMetadata> {
        let region = region.unwrap_or(DEFAULT_REGION);
        let (endpoint, sign_region) = match region {
            "cn-north-1" | "cn-northwest-1" => {
                (format!("https://sqs.{region}.amazonaws.com.cn"), region)
            }
            "eusc-de-east-1" => ("https://sqs.eusc-de-east-1.amazonaws.eu".to_owned(), region),
            "fips-ca-central-1" => (
                "https://sqs-fips.ca-central-1.amazonaws.com".to_owned(),
                "ca-central-1",
            ),
            "fips-ca-west-1" => (
                "https://sqs-fips.ca-west-1.amazonaws.com".to_owned(),
                "ca-west-1",
            ),
            "fips-us-east-1" => (
                "https://sqs-fips.us-east-1.amazonaws.com".to_owned(),
                "us-east-1",
            ),
            "fips-us-east-2" => (
                "https://sqs-fips.us-east-2.amazonaws.com".to_owned(),
                "us-east-2",
            ),
            "fips-us-west-1" => (
                "https://sqs-fips.us-west-1.amazonaws.com".to_owned(),
                "us-west-1",
            ),
            "fips-us-west-2" => (
                "https://sqs-fips.us-west-2.amazonaws.com".to_owned(),
                "us-west-2",
            ),
            "fips-us-gov-east-1" => (
                "https://sqs.us-gov-east-1.amazonaws.com".to_owned(),
                "us-gov-east-1",
            ),
            "fips-us-gov-west-1" => (
                "https://sqs.us-gov-west-1.amazonaws.com".to_owned(),
                "us-gov-west-1",
            ),
            "eu-isoe-west-1" => (
                "https://sqs.eu-isoe-west-1.cloud.adc-e.uk".to_owned(),
                region,
            ),
            "us-isob-west-1" => (
                "https://sqs.us-isob-west-1.sc2s.sgov.gov".to_owned(),
                region,
            ),
            "fips-us-iso-east-1" | "us-iso-east-1" => (
                "https://sqs.us-iso-east-1.c2s.ic.gov".to_owned(),
                "us-iso-east-1",
            ),
            "fips-us-iso-west-1" | "us-iso-west-1" => (
                "https://sqs.us-iso-west-1.c2s.ic.gov".to_owned(),
                "us-iso-west-1",
            ),
            "fips-us-isob-east-1" | "us-isob-east-1" => (
                "https://sqs.us-isob-east-1.sc2s.sgov.gov".to_owned(),
                "us-isob-east-1",
            ),
            "fips-us-isof-east-1" | "us-isof-east-1" => (
                "https://sqs.us-isof-east-1.csp.hci.ic.gov".to_owned(),
                "us-isof-east-1",
            ),
            "fips-us-isof-south-1" | "us-isof-south-1" => (
                "https://sqs.us-isof-south-1.csp.hci.ic.gov".to_owned(),
                "us-isof-south-1",
            ),
            _ => (format!("https://sqs.{region}.amazonaws.com"), region),
        };
        Ok(EndpointMetadata {
            endpoint,
            sign_region: sign_region.to_owned(),
            sign_service: "sqs".to_owned(),
            sign_versions: vec!["v4".to_owned()],
        })
    }
}

/// `SqsClient`. Clones share the client, as PHP passes it by handle.
#[derive(Clone)]
pub struct SqsClient {
    api: Shared<AbstractApi>,
}

impl ServiceClient for SqsClient {
    fn create(
        configuration: Configuration,
        credential_provider: Option<Box<dyn CredentialProvider>>,
        http_client: Option<SharedHttpClient>,
        logger: Option<SharedLogger>,
    ) -> Result<Self> {
        Self::new(configuration, credential_provider, http_client, logger)
    }
}

impl SqsClient {
    /// `new SqsClient($configuration, $credentialProvider, $httpClient,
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
                Box::new(SqsDefinition),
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

    /// `changeMessageVisibility($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn change_message_visibility(
        &self,
        input: &ChangeMessageVisibilityRequest,
    ) -> Result<ResultBase> {
        let response = self.send(
            input,
            "ChangeMessageVisibility",
            vec![
                ("InvalidAddress", INVALID_ADDRESS),
                ("InvalidSecurity", INVALID_SECURITY),
                ("MessageNotInflight", MESSAGE_NOT_INFLIGHT),
                ("QueueDoesNotExist", QUEUE_DOES_NOT_EXIST),
                ("ReceiptHandleIsInvalid", RECEIPT_HANDLE_IS_INVALID),
                ("RequestThrottled", REQUEST_THROTTLED),
                ("UnsupportedOperation", UNSUPPORTED_OPERATION),
            ],
        )?;
        Ok(ResultBase::new(response))
    }

    /// `createQueue($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn create_queue(&self, input: &CreateQueueRequest) -> Result<CreateQueueResult> {
        let response = self.send(
            input,
            "CreateQueue",
            vec![
                ("InvalidAddress", INVALID_ADDRESS),
                ("InvalidAttributeName", INVALID_ATTRIBUTE_NAME),
                ("InvalidAttributeValue", INVALID_ATTRIBUTE_VALUE),
                ("InvalidSecurity", INVALID_SECURITY),
                ("QueueDeletedRecently", QUEUE_DELETED_RECENTLY),
                ("QueueNameExists", QUEUE_NAME_EXISTS),
                ("RequestThrottled", REQUEST_THROTTLED),
                ("UnsupportedOperation", UNSUPPORTED_OPERATION),
            ],
        )?;
        Ok(CreateQueueResult::from_lazy(LazyResult::new(response)))
    }

    /// `deleteMessage($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn delete_message(&self, input: &DeleteMessageRequest) -> Result<ResultBase> {
        let response = self.send(
            input,
            "DeleteMessage",
            vec![
                ("InvalidAddress", INVALID_ADDRESS),
                ("InvalidIdFormat", INVALID_ID_FORMAT),
                ("InvalidSecurity", INVALID_SECURITY),
                ("QueueDoesNotExist", QUEUE_DOES_NOT_EXIST),
                ("ReceiptHandleIsInvalid", RECEIPT_HANDLE_IS_INVALID),
                ("RequestThrottled", REQUEST_THROTTLED),
                ("UnsupportedOperation", UNSUPPORTED_OPERATION),
            ],
        )?;
        Ok(ResultBase::new(response))
    }

    /// `getQueueAttributes($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn get_queue_attributes(
        &self,
        input: &GetQueueAttributesRequest,
    ) -> Result<GetQueueAttributesResult> {
        let response = self.send(
            input,
            "GetQueueAttributes",
            vec![
                ("InvalidAddress", INVALID_ADDRESS),
                ("InvalidAttributeName", INVALID_ATTRIBUTE_NAME),
                ("InvalidSecurity", INVALID_SECURITY),
                ("QueueDoesNotExist", QUEUE_DOES_NOT_EXIST),
                ("RequestThrottled", REQUEST_THROTTLED),
                ("UnsupportedOperation", UNSUPPORTED_OPERATION),
            ],
        )?;
        Ok(GetQueueAttributesResult::from_lazy(LazyResult::new(
            response,
        )))
    }

    /// The response of `getQueueUrl()`, which `queueExists()` and its
    /// waiter read too.
    pub(crate) fn get_queue_url_response(&self, input: &GetQueueUrlRequest) -> Result<Response> {
        self.send(
            input,
            "GetQueueUrl",
            vec![
                ("InvalidAddress", INVALID_ADDRESS),
                ("InvalidSecurity", INVALID_SECURITY),
                ("QueueDoesNotExist", QUEUE_DOES_NOT_EXIST),
                ("RequestThrottled", REQUEST_THROTTLED),
                ("UnsupportedOperation", UNSUPPORTED_OPERATION),
            ],
        )
    }

    /// `getQueueUrl($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn get_queue_url(&self, input: &GetQueueUrlRequest) -> Result<GetQueueUrlResult> {
        let response = self.get_queue_url_response(input)?;
        Ok(GetQueueUrlResult::from_lazy(LazyResult::new(response)))
    }

    /// `purgeQueue($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn purge_queue(&self, input: &PurgeQueueRequest) -> Result<ResultBase> {
        let response = self.send(
            input,
            "PurgeQueue",
            vec![
                ("InvalidAddress", INVALID_ADDRESS),
                ("InvalidSecurity", INVALID_SECURITY),
                ("PurgeQueueInProgress", PURGE_QUEUE_IN_PROGRESS),
                ("QueueDoesNotExist", QUEUE_DOES_NOT_EXIST),
                ("RequestThrottled", REQUEST_THROTTLED),
                ("UnsupportedOperation", UNSUPPORTED_OPERATION),
            ],
        )?;
        Ok(ResultBase::new(response))
    }

    /// `queueExists($input)`: a waiter on `GetQueueUrl`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn queue_exists(&self, input: &GetQueueUrlRequest) -> Result<QueueExistsWaiter> {
        let response = self.get_queue_url_response(input)?;
        Ok(QueueExistsWaiter::new(
            response,
            self.clone(),
            input.clone(),
        ))
    }

    /// `receiveMessage($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn receive_message(&self, input: &ReceiveMessageRequest) -> Result<ReceiveMessageResult> {
        let mut mapping: Mapping = vec![
            ("InvalidAddress", INVALID_ADDRESS),
            ("InvalidSecurity", INVALID_SECURITY),
        ];
        mapping.extend(KMS);
        mapping.extend([
            ("OverLimit", OVER_LIMIT),
            ("QueueDoesNotExist", QUEUE_DOES_NOT_EXIST),
            ("RequestThrottled", REQUEST_THROTTLED),
            ("UnsupportedOperation", UNSUPPORTED_OPERATION),
        ]);
        let response = self.send(input, "ReceiveMessage", mapping)?;
        Ok(ReceiveMessageResult::from_lazy(LazyResult::new(response)))
    }

    /// `sendMessage($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn send_message(&self, input: &SendMessageRequest) -> Result<SendMessageResult> {
        let mut mapping: Mapping = vec![
            ("InvalidAddress", INVALID_ADDRESS),
            ("InvalidMessageContents", INVALID_MESSAGE_CONTENTS),
            ("InvalidSecurity", INVALID_SECURITY),
        ];
        mapping.extend(KMS);
        mapping.extend([
            ("QueueDoesNotExist", QUEUE_DOES_NOT_EXIST),
            ("RequestThrottled", REQUEST_THROTTLED),
            ("UnsupportedOperation", UNSUPPORTED_OPERATION),
        ]);
        let response = self.send(input, "SendMessage", mapping)?;
        Ok(SendMessageResult::from_lazy(LazyResult::new(response)))
    }

    /// `addPermission($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn add_permission(&self, input: &AddPermissionRequest) -> Result<ResultBase> {
        let response = self.send(
            input,
            "AddPermission",
            vec![
                ("InvalidAddress", INVALID_ADDRESS),
                ("InvalidSecurity", INVALID_SECURITY),
                ("OverLimit", OVER_LIMIT),
                ("QueueDoesNotExist", QUEUE_DOES_NOT_EXIST),
                ("RequestThrottled", REQUEST_THROTTLED),
                ("UnsupportedOperation", UNSUPPORTED_OPERATION),
            ],
        )?;
        Ok(ResultBase::new(response))
    }

    /// `cancelMessageMoveTask($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn cancel_message_move_task(
        &self,
        input: &CancelMessageMoveTaskRequest,
    ) -> Result<CancelMessageMoveTaskResult> {
        let response = self.send(
            input,
            "CancelMessageMoveTask",
            vec![
                ("InvalidAddress", INVALID_ADDRESS),
                ("InvalidSecurity", INVALID_SECURITY),
                ("RequestThrottled", REQUEST_THROTTLED),
                ("ResourceNotFoundException", RESOURCE_NOT_FOUND),
                ("UnsupportedOperation", UNSUPPORTED_OPERATION),
            ],
        )?;
        Ok(CancelMessageMoveTaskResult::from_response(response))
    }

    /// `changeMessageVisibilityBatch($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn change_message_visibility_batch(
        &self,
        input: &ChangeMessageVisibilityBatchRequest,
    ) -> Result<ChangeMessageVisibilityBatchResult> {
        let response = self.send(
            input,
            "ChangeMessageVisibilityBatch",
            vec![
                ("BatchEntryIdsNotDistinct", BATCH_ENTRY_IDS_NOT_DISTINCT),
                ("EmptyBatchRequest", EMPTY_BATCH_REQUEST),
                ("InvalidAddress", INVALID_ADDRESS),
                ("InvalidBatchEntryId", INVALID_BATCH_ENTRY_ID),
                ("InvalidSecurity", INVALID_SECURITY),
                ("QueueDoesNotExist", QUEUE_DOES_NOT_EXIST),
                ("RequestThrottled", REQUEST_THROTTLED),
                (
                    "TooManyEntriesInBatchRequest",
                    TOO_MANY_ENTRIES_IN_BATCH_REQUEST,
                ),
                ("UnsupportedOperation", UNSUPPORTED_OPERATION),
            ],
        )?;
        Ok(ChangeMessageVisibilityBatchResult::from_response(response))
    }

    /// `deleteMessageBatch($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn delete_message_batch(
        &self,
        input: &DeleteMessageBatchRequest,
    ) -> Result<DeleteMessageBatchResult> {
        let response = self.send(
            input,
            "DeleteMessageBatch",
            vec![
                ("BatchEntryIdsNotDistinct", BATCH_ENTRY_IDS_NOT_DISTINCT),
                ("EmptyBatchRequest", EMPTY_BATCH_REQUEST),
                ("InvalidAddress", INVALID_ADDRESS),
                ("InvalidBatchEntryId", INVALID_BATCH_ENTRY_ID),
                ("InvalidSecurity", INVALID_SECURITY),
                ("QueueDoesNotExist", QUEUE_DOES_NOT_EXIST),
                ("RequestThrottled", REQUEST_THROTTLED),
                (
                    "TooManyEntriesInBatchRequest",
                    TOO_MANY_ENTRIES_IN_BATCH_REQUEST,
                ),
                ("UnsupportedOperation", UNSUPPORTED_OPERATION),
            ],
        )?;
        Ok(DeleteMessageBatchResult::from_response(response))
    }

    /// `deleteQueue($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn delete_queue(&self, input: &DeleteQueueRequest) -> Result<ResultBase> {
        let response = self.send(
            input,
            "DeleteQueue",
            vec![
                ("InvalidAddress", INVALID_ADDRESS),
                ("InvalidSecurity", INVALID_SECURITY),
                ("QueueDoesNotExist", QUEUE_DOES_NOT_EXIST),
                ("RequestThrottled", REQUEST_THROTTLED),
                ("UnsupportedOperation", UNSUPPORTED_OPERATION),
            ],
        )?;
        Ok(ResultBase::new(response))
    }

    /// `listDeadLetterSourceQueues($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn list_dead_letter_source_queues(
        &self,
        input: &ListDeadLetterSourceQueuesRequest,
    ) -> Result<ListDeadLetterSourceQueuesResult> {
        let response = self.send(
            input,
            "ListDeadLetterSourceQueues",
            vec![
                ("InvalidAddress", INVALID_ADDRESS),
                ("InvalidSecurity", INVALID_SECURITY),
                ("QueueDoesNotExist", QUEUE_DOES_NOT_EXIST),
                ("RequestThrottled", REQUEST_THROTTLED),
                ("UnsupportedOperation", UNSUPPORTED_OPERATION),
            ],
        )?;
        Ok(ListDeadLetterSourceQueuesResult::new(
            response,
            self.clone(),
            input.clone(),
        ))
    }

    /// `listMessageMoveTasks($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn list_message_move_tasks(
        &self,
        input: &ListMessageMoveTasksRequest,
    ) -> Result<ListMessageMoveTasksResult> {
        let response = self.send(
            input,
            "ListMessageMoveTasks",
            vec![
                ("InvalidAddress", INVALID_ADDRESS),
                ("InvalidSecurity", INVALID_SECURITY),
                ("RequestThrottled", REQUEST_THROTTLED),
                ("ResourceNotFoundException", RESOURCE_NOT_FOUND),
                ("UnsupportedOperation", UNSUPPORTED_OPERATION),
            ],
        )?;
        Ok(ListMessageMoveTasksResult::from_response(response))
    }

    /// `listQueues($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn list_queues(&self, input: &ListQueuesRequest) -> Result<ListQueuesResult> {
        let response = self.send(
            input,
            "ListQueues",
            vec![
                ("InvalidAddress", INVALID_ADDRESS),
                ("InvalidSecurity", INVALID_SECURITY),
                ("RequestThrottled", REQUEST_THROTTLED),
                ("UnsupportedOperation", UNSUPPORTED_OPERATION),
            ],
        )?;
        Ok(ListQueuesResult::new(response, self.clone(), input.clone()))
    }

    /// `sendMessageBatch($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn send_message_batch(
        &self,
        input: &SendMessageBatchRequest,
    ) -> Result<SendMessageBatchResult> {
        let response = self.send(
            input,
            "SendMessageBatch",
            vec![
                ("BatchEntryIdsNotDistinct", BATCH_ENTRY_IDS_NOT_DISTINCT),
                ("BatchRequestTooLong", BATCH_REQUEST_TOO_LONG),
                ("EmptyBatchRequest", EMPTY_BATCH_REQUEST),
                ("InvalidAddress", INVALID_ADDRESS),
                ("InvalidBatchEntryId", INVALID_BATCH_ENTRY_ID),
                ("InvalidSecurity", INVALID_SECURITY),
                ("KmsAccessDenied", KMS_ACCESS_DENIED),
                ("KmsDisabled", KMS_DISABLED),
                ("KmsInvalidKeyUsage", KMS_INVALID_KEY_USAGE),
                ("KmsInvalidState", KMS_INVALID_STATE),
                ("KmsNotFound", KMS_NOT_FOUND),
                ("KmsOptInRequired", KMS_OPT_IN_REQUIRED),
                ("KmsThrottled", KMS_THROTTLED),
                ("QueueDoesNotExist", QUEUE_DOES_NOT_EXIST),
                ("RequestThrottled", REQUEST_THROTTLED),
                (
                    "TooManyEntriesInBatchRequest",
                    TOO_MANY_ENTRIES_IN_BATCH_REQUEST,
                ),
                ("UnsupportedOperation", UNSUPPORTED_OPERATION),
            ],
        )?;
        Ok(SendMessageBatchResult::from_response(response))
    }

    /// `startMessageMoveTask($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn start_message_move_task(
        &self,
        input: &StartMessageMoveTaskRequest,
    ) -> Result<StartMessageMoveTaskResult> {
        let response = self.send(
            input,
            "StartMessageMoveTask",
            vec![
                ("InvalidAddress", INVALID_ADDRESS),
                ("InvalidSecurity", INVALID_SECURITY),
                ("RequestThrottled", REQUEST_THROTTLED),
                ("ResourceNotFoundException", RESOURCE_NOT_FOUND),
                ("UnsupportedOperation", UNSUPPORTED_OPERATION),
            ],
        )?;
        Ok(StartMessageMoveTaskResult::from_response(response))
    }
}
