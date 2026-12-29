//! Upstream: async-aws/sso tests/Unit/Result/ListAccountRolesResponseTest.php

use php2rs_async_aws_sso::input::ListAccountRolesRequest;
use php2rs_async_aws_sso::result::ListAccountRolesResponse;

use crate::support::{client, response};

const JSON: &str = r#"{
            "nextToken": "eyJuZXh0VG9rZW4iOm51bGx9",
            "roleList": [
                {
                    "roleName": "AdministratorAccess",
                    "accountId": "123456789011"
                },
                {
                    "roleName": "ReadOnlyAccess",
                    "accountId": "123456789011"
                }
            ]
        }"#;

#[test]
fn testListAccountRolesResponse() {
    let result =
        ListAccountRolesResponse::new(response(JSON), client(), ListAccountRolesRequest::default());
    assert_eq!(
        result.get_next_token().unwrap().as_deref(),
        Some("eyJuZXh0VG9rZW4iOm51bGx9")
    );
    let role_list = result
        .get_role_list(true)
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(role_list.len(), 2);
    assert_eq!(role_list[0].get_role_name(), Some("AdministratorAccess"));
    assert_eq!(role_list[0].get_account_id(), Some("123456789011"));
    assert_eq!(role_list[1].get_role_name(), Some("ReadOnlyAccess"));
    assert_eq!(role_list[1].get_account_id(), Some("123456789011"));
}
