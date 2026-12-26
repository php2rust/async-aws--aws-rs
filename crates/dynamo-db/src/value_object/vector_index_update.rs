//! `VectorIndexUpdate`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/VectorIndexUpdate.php

use php2rs_async_aws_core::exception::Result;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use super::{CreateVectorIndexAction, DeleteVectorIndexAction};

/// `VectorIndexUpdate`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VectorIndexUpdate {
    /// `Create`.
    pub create: Option<CreateVectorIndexAction>,
    /// `Delete`.
    pub delete: Option<DeleteVectorIndexAction>,
}

impl VectorIndexUpdate {
    /// `getCreate()`.
    #[must_use]
    pub const fn get_create(&self) -> Option<&CreateVectorIndexAction> {
        self.create.as_ref()
    }

    /// `getDelete()`.
    #[must_use]
    pub const fn get_delete(&self) -> Option<&DeleteVectorIndexAction> {
        self.delete.as_ref()
    }

    /// `requestBody()`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for a name that an enum does not know.
    pub fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        if let Some(value) = &self.create {
            body.insert(Key::from("Create"), value.request_body().map(Value::Array)?);
        }
        if let Some(value) = &self.delete {
            body.insert(Key::from("Delete"), Value::Array(value.request_body()));
        }
        Ok(body)
    }
}
