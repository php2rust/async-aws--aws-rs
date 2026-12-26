//! The result of `DescribeEndpoints`.
//!
//! Upstream: async-aws/dynamo-db src/Result/DescribeEndpointsResponse.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::json;
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::result_type;

use super::read;
use crate::value_object::Endpoint;

/// The fields of `DescribeEndpointsResponse`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DescribeEndpointsData {
    /// `Endpoints`.
    pub endpoints: Vec<Endpoint>,
}

/// `DescribeEndpointsResponse`.
#[derive(Debug)]
pub struct DescribeEndpointsResponse(LazyResult<DescribeEndpointsData>);

result_type!(
    DescribeEndpointsResponse,
    DescribeEndpointsData,
    "AsyncAws\\DynamoDb\\Result\\DescribeEndpointsResponse"
);

impl DescribeEndpointsResponse {
    fn data(&self) -> Result<&DescribeEndpointsData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(DescribeEndpointsData {
                endpoints: json::array(&data, "Endpoints")
                    .map_or_default(|list| json::items(list, read::endpoint)),
            })
        })
    }

    /// `getEndpoints()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_endpoints(&self) -> Result<Vec<Endpoint>> {
        Ok(self.data()?.endpoints.clone())
    }
}
