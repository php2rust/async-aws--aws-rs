//! The result of `CreateEndpoint`.
//!
//! Upstream: async-aws/sns src/Result/CreateEndpointResponse.php

use php2rs_async_aws_core::exception::{Error, Result};
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::result_type;
use php2rs_async_aws_core::xml;

/// The fields of `CreateEndpointResponse`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CreateEndpointData {
    /// `EndpointArn`.
    pub endpoint_arn: Option<String>,
}

/// `CreateEndpointResponse`.
#[derive(Debug)]
pub struct CreateEndpointResponse(LazyResult<CreateEndpointData>);

result_type!(
    CreateEndpointResponse,
    CreateEndpointData,
    "AsyncAws\\Sns\\Result\\CreateEndpointResponse"
);

impl CreateEndpointResponse {
    fn data(&self) -> Result<&CreateEndpointData> {
        self.0.data(|response| {
            let content = response.get_content()?;
            let document = xml::parse(content.as_bytes()).map_err(Error::runtime)?;
            let data = xml::Element::root(&document).child("CreatePlatformEndpointResult");
            Ok(CreateEndpointData {
                endpoint_arn: xml::text(&data, "EndpointArn"),
            })
        })
    }

    /// `getEndpointArn()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_endpoint_arn(&self) -> Result<Option<String>> {
        Ok(self.data()?.endpoint_arn.clone())
    }
}
