//! The input of `AddPermission`.
//!
//! Upstream: async-aws/sqs src/Input/AddPermissionRequest.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload;
use php2rs_async_aws_core::request::{Request, json_rpc_request};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `AddPermissionRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AddPermissionRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `QueueUrl`.
    pub queue_url: Option<String>,
    /// `Label`.
    pub label: Option<String>,
    /// `AWSAccountIds`.
    pub aws_account_ids: Option<Vec<String>>,
    /// `Actions`.
    pub actions: Option<Vec<String>>,
}

impl AddPermissionRequest {
    const CLASS: &'static str = "AsyncAws\\Sqs\\Input\\AddPermissionRequest";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value = payload::required(self.queue_url.as_deref(), "QueueUrl", Self::CLASS)?;
        body.insert(Key::from("QueueUrl"), Value::from(value));
        let value = payload::required(self.label.as_deref(), "Label", Self::CLASS)?;
        body.insert(Key::from("Label"), Value::from(value));
        let value = payload::required(
            self.aws_account_ids.as_deref(),
            "AWSAccountIds",
            Self::CLASS,
        )?;
        body.insert(Key::from("AWSAccountIds"), payload::strings(value));
        let value = payload::required(self.actions.as_deref(), "Actions", Self::CLASS)?;
        body.insert(Key::from("Actions"), payload::strings(value));
        Ok(body)
    }
}

impl Input for AddPermissionRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_request("AmazonSQS.AddPermission", &self.request_body()?)
    }
}
