//! `TransactWriteItem`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/TransactWriteItem.php

use php2rs_async_aws_core::exception::Result;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use super::{ConditionCheck, Delete, Put, Update};

/// `TransactWriteItem`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TransactWriteItem {
    /// `ConditionCheck`.
    pub condition_check: Option<ConditionCheck>,
    /// `Put`.
    pub put: Option<Put>,
    /// `Delete`.
    pub delete: Option<Delete>,
    /// `Update`.
    pub update: Option<Update>,
}

impl TransactWriteItem {
    /// `getConditionCheck()`.
    #[must_use]
    pub const fn get_condition_check(&self) -> Option<&ConditionCheck> {
        self.condition_check.as_ref()
    }

    /// `getDelete()`.
    #[must_use]
    pub const fn get_delete(&self) -> Option<&Delete> {
        self.delete.as_ref()
    }

    /// `getPut()`.
    #[must_use]
    pub const fn get_put(&self) -> Option<&Put> {
        self.put.as_ref()
    }

    /// `getUpdate()`.
    #[must_use]
    pub const fn get_update(&self) -> Option<&Update> {
        self.update.as_ref()
    }

    /// `requestBody()`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for a name that an enum does not know.
    pub fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        if let Some(value) = &self.condition_check {
            body.insert(
                Key::from("ConditionCheck"),
                value.request_body().map(Value::Array)?,
            );
        }
        if let Some(value) = &self.put {
            body.insert(Key::from("Put"), value.request_body().map(Value::Array)?);
        }
        if let Some(value) = &self.delete {
            body.insert(Key::from("Delete"), value.request_body().map(Value::Array)?);
        }
        if let Some(value) = &self.update {
            body.insert(Key::from("Update"), value.request_body().map(Value::Array)?);
        }
        Ok(body)
    }
}
