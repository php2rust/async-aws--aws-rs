//! `ReplicationGroupUpdate`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/ReplicationGroupUpdate.php

use php2rs_async_aws_core::exception::Result;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use super::{
    CreateReplicationGroupMemberAction, DeleteReplicationGroupMemberAction,
    UpdateReplicationGroupMemberAction,
};

/// `ReplicationGroupUpdate`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReplicationGroupUpdate {
    /// `Create`.
    pub create: Option<CreateReplicationGroupMemberAction>,
    /// `Update`.
    pub update: Option<UpdateReplicationGroupMemberAction>,
    /// `Delete`.
    pub delete: Option<DeleteReplicationGroupMemberAction>,
}

impl ReplicationGroupUpdate {
    /// `getCreate()`.
    #[must_use]
    pub const fn get_create(&self) -> Option<&CreateReplicationGroupMemberAction> {
        self.create.as_ref()
    }

    /// `getDelete()`.
    #[must_use]
    pub const fn get_delete(&self) -> Option<&DeleteReplicationGroupMemberAction> {
        self.delete.as_ref()
    }

    /// `getUpdate()`.
    #[must_use]
    pub const fn get_update(&self) -> Option<&UpdateReplicationGroupMemberAction> {
        self.update.as_ref()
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
        if let Some(value) = &self.update {
            body.insert(Key::from("Update"), value.request_body().map(Value::Array)?);
        }
        if let Some(value) = &self.delete {
            body.insert(Key::from("Delete"), Value::Array(value.request_body()));
        }
        Ok(body)
    }
}
