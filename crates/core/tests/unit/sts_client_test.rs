//! Upstream: async-aws/core tests/Unit/StsClientTest.php

use php2rs_async_aws_core::Shared;
use php2rs_async_aws_core::configuration::Configuration;
use php2rs_async_aws_core::credentials::NullProvider;
use php2rs_async_aws_core::sts::{
    AssumeRoleRequest, AssumeRoleWithWebIdentityRequest, GetCallerIdentityRequest, StsClient,
};
use php2rs_compatibility_tools::value::PhpArray;
use symfony_http_client::mock_http_client::{MockHttpClient, ResponseFactory};

fn client() -> StsClient {
    StsClient::new(
        Configuration::create(&PhpArray::new()).unwrap(),
        Some(Box::new(NullProvider)),
        Some(Shared::new(MockHttpClient::new(
            ResponseFactory::None,
            None,
        ))),
        None,
    )
    .unwrap()
}

#[test]
fn testAssumeRole() {
    let input = AssumeRoleRequest {
        role_arn: Some("change me".to_owned()),
        role_session_name: Some("change me".to_owned()),
        ..AssumeRoleRequest::default()
    };
    let result = client().assume_role(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testAssumeRoleWithWebIdentity() {
    let input = AssumeRoleWithWebIdentityRequest {
        role_arn: Some("change me".to_owned()),
        role_session_name: Some("change me".to_owned()),
        web_identity_token: Some("change me".to_owned()),
        ..AssumeRoleWithWebIdentityRequest::default()
    };
    let result = client().assume_role_with_web_identity(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testGetCallerIdentity() {
    let input = GetCallerIdentityRequest::default();
    let result = client().get_caller_identity(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}
