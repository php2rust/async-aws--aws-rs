//! `GlobalTableWitnessGroupUpdate`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/GlobalTableWitnessGroupUpdate.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use super::{CreateGlobalTableWitnessGroupMemberAction, DeleteGlobalTableWitnessGroupMemberAction};

/// `GlobalTableWitnessGroupUpdate`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GlobalTableWitnessGroupUpdate {
    /// `Create`.
    pub create: Option<CreateGlobalTableWitnessGroupMemberAction>,
    /// `Delete`.
    pub delete: Option<DeleteGlobalTableWitnessGroupMemberAction>,
}

impl GlobalTableWitnessGroupUpdate {
    /// `getCreate()`.
    #[must_use]
    pub const fn get_create(&self) -> Option<&CreateGlobalTableWitnessGroupMemberAction> {
        self.create.as_ref()
    }

    /// `getDelete()`.
    #[must_use]
    pub const fn get_delete(&self) -> Option<&DeleteGlobalTableWitnessGroupMemberAction> {
        self.delete.as_ref()
    }

    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut body = PhpArray::new();
        if let Some(value) = &self.create {
            body.insert(Key::from("Create"), Value::Array(value.request_body()));
        }
        if let Some(value) = &self.delete {
            body.insert(Key::from("Delete"), Value::Array(value.request_body()));
        }
        body
    }
}
