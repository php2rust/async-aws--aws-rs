//! The result of `CreateEmailIdentity`.
//!
//! Upstream: async-aws/ses src/Result/CreateEmailIdentityResponse.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::json;
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::result_type;

use super::read;
use crate::enums::identity_type;
use crate::value_object::DkimAttributes;

/// The fields of `CreateEmailIdentityResponse`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CreateEmailIdentityData {
    /// `IdentityType`.
    pub identity_type: Option<String>,
    /// `VerifiedForSendingStatus`.
    pub verified_for_sending_status: Option<bool>,
    /// `DkimAttributes`.
    pub dkim_attributes: Option<DkimAttributes>,
}

/// `CreateEmailIdentityResponse`.
#[derive(Debug)]
pub struct CreateEmailIdentityResponse(LazyResult<CreateEmailIdentityData>);

result_type!(
    CreateEmailIdentityResponse,
    CreateEmailIdentityData,
    "AsyncAws\\Ses\\Result\\CreateEmailIdentityResponse"
);

impl CreateEmailIdentityResponse {
    fn data(&self) -> Result<&CreateEmailIdentityData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(CreateEmailIdentityData {
                identity_type: json::enumeration(&data, "IdentityType", identity_type::exists),
                verified_for_sending_status: json::boolean(&data, "VerifiedForSendingStatus"),
                dkim_attributes: json::filled(&data, "DkimAttributes").map(read::dkim_attributes),
            })
        })
    }

    /// `getDkimAttributes()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_dkim_attributes(&self) -> Result<Option<DkimAttributes>> {
        Ok(self.data()?.dkim_attributes.clone())
    }

    /// `getIdentityType()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_identity_type(&self) -> Result<Option<String>> {
        Ok(self.data()?.identity_type.clone())
    }

    /// `getVerifiedForSendingStatus()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_verified_for_sending_status(&self) -> Result<Option<bool>> {
        Ok(self.data()?.verified_for_sending_status)
    }
}
