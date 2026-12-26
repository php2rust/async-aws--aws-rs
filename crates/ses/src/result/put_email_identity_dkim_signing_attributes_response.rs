//! The result of `PutEmailIdentityDkimSigningAttributes`.
//!
//! Upstream: async-aws/ses src/Result/PutEmailIdentityDkimSigningAttributesResponse.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::json;
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::result_type;

use crate::enums::dkim_status;

/// The fields of `PutEmailIdentityDkimSigningAttributesResponse`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PutEmailIdentityDkimSigningAttributesData {
    /// `DkimStatus`.
    pub dkim_status: Option<String>,
    /// `DkimTokens`.
    pub dkim_tokens: Vec<String>,
    /// `SigningHostedZone`.
    pub signing_hosted_zone: Option<String>,
}

/// `PutEmailIdentityDkimSigningAttributesResponse`.
#[derive(Debug)]
pub struct PutEmailIdentityDkimSigningAttributesResponse(
    LazyResult<PutEmailIdentityDkimSigningAttributesData>,
);

result_type!(
    PutEmailIdentityDkimSigningAttributesResponse,
    PutEmailIdentityDkimSigningAttributesData,
    "AsyncAws\\Ses\\Result\\PutEmailIdentityDkimSigningAttributesResponse"
);

impl PutEmailIdentityDkimSigningAttributesResponse {
    fn data(&self) -> Result<&PutEmailIdentityDkimSigningAttributesData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(PutEmailIdentityDkimSigningAttributesData {
                dkim_status: json::enumeration(&data, "DkimStatus", dkim_status::exists),
                dkim_tokens: json::filled(&data, "DkimTokens").map_or_default(json::strings),
                signing_hosted_zone: json::string(&data, "SigningHostedZone"),
            })
        })
    }

    /// `getDkimStatus()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_dkim_status(&self) -> Result<Option<String>> {
        Ok(self.data()?.dkim_status.clone())
    }

    /// `getDkimTokens()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_dkim_tokens(&self) -> Result<Vec<String>> {
        Ok(self.data()?.dkim_tokens.clone())
    }

    /// `getSigningHostedZone()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_signing_hosted_zone(&self) -> Result<Option<String>> {
        Ok(self.data()?.signing_hosted_zone.clone())
    }
}
