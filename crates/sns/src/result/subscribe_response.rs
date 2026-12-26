//! The result of `Subscribe`.
//!
//! Upstream: async-aws/sns src/Result/SubscribeResponse.php

use php2rs_async_aws_core::exception::{Error, Result};
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::result_type;
use php2rs_async_aws_core::xml;

/// The fields of `SubscribeResponse`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SubscribeData {
    /// `SubscriptionArn`.
    pub subscription_arn: Option<String>,
}

/// `SubscribeResponse`.
#[derive(Debug)]
pub struct SubscribeResponse(LazyResult<SubscribeData>);

result_type!(
    SubscribeResponse,
    SubscribeData,
    "AsyncAws\\Sns\\Result\\SubscribeResponse"
);

impl SubscribeResponse {
    fn data(&self) -> Result<&SubscribeData> {
        self.0.data(|response| {
            let content = response.get_content()?;
            let document = xml::parse(content.as_bytes()).map_err(Error::runtime)?;
            let data = xml::Element::root(&document).child("SubscribeResult");
            Ok(SubscribeData {
                subscription_arn: xml::text(&data, "SubscriptionArn"),
            })
        })
    }

    /// `getSubscriptionArn()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_subscription_arn(&self) -> Result<Option<String>> {
        Ok(self.data()?.subscription_arn.clone())
    }
}
