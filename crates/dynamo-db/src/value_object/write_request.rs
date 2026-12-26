//! `WriteRequest`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/WriteRequest.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use super::{DeleteRequest, PutRequest};

/// `WriteRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WriteRequest {
    /// `PutRequest`.
    pub put_request: Option<PutRequest>,
    /// `DeleteRequest`.
    pub delete_request: Option<DeleteRequest>,
}

impl WriteRequest {
    /// `getDeleteRequest()`.
    #[must_use]
    pub const fn get_delete_request(&self) -> Option<&DeleteRequest> {
        self.delete_request.as_ref()
    }

    /// `getPutRequest()`.
    #[must_use]
    pub const fn get_put_request(&self) -> Option<&PutRequest> {
        self.put_request.as_ref()
    }

    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut body = PhpArray::new();
        if let Some(value) = &self.put_request {
            body.insert(Key::from("PutRequest"), Value::Array(value.request_body()));
        }
        if let Some(value) = &self.delete_request {
            body.insert(
                Key::from("DeleteRequest"),
                Value::Array(value.request_body()),
            );
        }
        body
    }
}
