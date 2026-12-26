//! The result of `GetEmailIdentity`.
//!
//! Upstream: async-aws/ses src/Result/GetEmailIdentityResponse.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::json;
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::result_type;

use super::read;
use crate::enums::{identity_type, verification_status};
use crate::value_object::{DkimAttributes, MailFromAttributes, Tag, VerificationInfo};

/// The fields of `GetEmailIdentityResponse`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GetEmailIdentityData {
    /// `IdentityType`.
    pub identity_type: Option<String>,
    /// `FeedbackForwardingStatus`.
    pub feedback_forwarding_status: Option<bool>,
    /// `VerifiedForSendingStatus`.
    pub verified_for_sending_status: Option<bool>,
    /// `DkimAttributes`.
    pub dkim_attributes: Option<DkimAttributes>,
    /// `MailFromAttributes`.
    pub mail_from_attributes: Option<MailFromAttributes>,
    /// `Policies`.
    pub policies: Vec<(String, String)>,
    /// `Tags`.
    pub tags: Vec<Tag>,
    /// `ConfigurationSetName`.
    pub configuration_set_name: Option<String>,
    /// `VerificationStatus`.
    pub verification_status: Option<String>,
    /// `VerificationInfo`.
    pub verification_info: Option<VerificationInfo>,
}

/// `GetEmailIdentityResponse`.
#[derive(Debug)]
pub struct GetEmailIdentityResponse(LazyResult<GetEmailIdentityData>);

result_type!(
    GetEmailIdentityResponse,
    GetEmailIdentityData,
    "AsyncAws\\Ses\\Result\\GetEmailIdentityResponse"
);

impl GetEmailIdentityResponse {
    fn data(&self) -> Result<&GetEmailIdentityData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(GetEmailIdentityData {
                identity_type: json::enumeration(&data, "IdentityType", identity_type::exists),
                feedback_forwarding_status: json::boolean(&data, "FeedbackForwardingStatus"),
                verified_for_sending_status: json::boolean(&data, "VerifiedForSendingStatus"),
                dkim_attributes: json::filled(&data, "DkimAttributes").map(read::dkim_attributes),
                mail_from_attributes: json::filled(&data, "MailFromAttributes")
                    .map(read::mail_from_attributes),
                policies: json::filled(&data, "Policies").map_or_default(json::string_entries),
                tags: json::filled(&data, "Tags")
                    .map_or_default(|list| json::items(list, read::tag)),
                configuration_set_name: json::string(&data, "ConfigurationSetName"),
                verification_status: json::enumeration(
                    &data,
                    "VerificationStatus",
                    verification_status::exists,
                ),
                verification_info: json::filled(&data, "VerificationInfo")
                    .map(read::verification_info),
            })
        })
    }

    /// `getConfigurationSetName()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_configuration_set_name(&self) -> Result<Option<String>> {
        Ok(self.data()?.configuration_set_name.clone())
    }

    /// `getDkimAttributes()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_dkim_attributes(&self) -> Result<Option<DkimAttributes>> {
        Ok(self.data()?.dkim_attributes.clone())
    }

    /// `getFeedbackForwardingStatus()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_feedback_forwarding_status(&self) -> Result<Option<bool>> {
        Ok(self.data()?.feedback_forwarding_status)
    }

    /// `getIdentityType()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_identity_type(&self) -> Result<Option<String>> {
        Ok(self.data()?.identity_type.clone())
    }

    /// `getMailFromAttributes()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_mail_from_attributes(&self) -> Result<Option<MailFromAttributes>> {
        Ok(self.data()?.mail_from_attributes.clone())
    }

    /// `getPolicies()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_policies(&self) -> Result<Vec<(String, String)>> {
        Ok(self.data()?.policies.clone())
    }

    /// `getTags()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_tags(&self) -> Result<Vec<Tag>> {
        Ok(self.data()?.tags.clone())
    }

    /// `getVerificationInfo()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_verification_info(&self) -> Result<Option<VerificationInfo>> {
        Ok(self.data()?.verification_info.clone())
    }

    /// `getVerificationStatus()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_verification_status(&self) -> Result<Option<String>> {
        Ok(self.data()?.verification_status.clone())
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
