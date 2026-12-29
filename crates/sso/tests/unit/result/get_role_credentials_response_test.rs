//! Upstream: async-aws/sso tests/Unit/Result/GetRoleCredentialsResponseTest.php

use php2rs_async_aws_sso::result::GetRoleCredentialsResponse;
use php2rs_async_aws_sso::value_object::RoleCredentials;

use crate::support::response;

const JSON: &str = r#"{
           "roleCredentials": {
              "accessKeyId": "AccessKeyId",
              "expiration": 1689063192,
              "secretAccessKey": "SecretAccessKey",
              "sessionToken": "SessionToken"
           }
        }"#;

#[test]
fn testGetRoleCredentialsResponse() {
    let result = GetRoleCredentialsResponse::new(response(JSON));
    let expected = RoleCredentials {
        access_key_id: Some("AccessKeyId".to_owned()),
        secret_access_key: Some("SecretAccessKey".to_owned()),
        session_token: Some("SessionToken".to_owned()),
        expiration: Some(1_689_063_192),
    };
    assert_eq!(result.get_role_credentials().unwrap(), Some(expected));
}
