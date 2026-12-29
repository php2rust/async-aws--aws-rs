//! Upstream: async-aws/sso tests/Unit/SsoClientTest.php

use php2rs_async_aws_sso::input::{
    GetRoleCredentialsRequest, ListAccountRolesRequest, ListAccountsRequest,
};

use crate::support::client;

#[test]
fn testGetRoleCredentials() {
    let input = GetRoleCredentialsRequest {
        role_name: Some("RoleName".to_owned()),
        account_id: Some("AccountId".to_owned()),
        access_token: Some("AccessToken".to_owned()),
        ..GetRoleCredentialsRequest::default()
    };
    let result = client().get_role_credentials(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testListAccountRoles() {
    let input = ListAccountRolesRequest {
        access_token: Some("eyJlbmMiOiJBMjU2R0NNIn0EXAMPLEACCESSTOKEN".to_owned()),
        account_id: Some("123456789011".to_owned()),
        ..ListAccountRolesRequest::default()
    };
    let result = client().list_account_roles(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testListAccounts() {
    let input = ListAccountsRequest {
        access_token: Some("eyJlbmMiOiJBMjU2R0NNIn0EXAMPLEACCESSTOKEN".to_owned()),
        ..ListAccountsRequest::default()
    };
    let result = client().list_accounts(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}
