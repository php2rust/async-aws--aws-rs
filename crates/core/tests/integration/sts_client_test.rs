//! Upstream: async-aws/core tests/Integration/StsClientTest.php

use std::env;

use php2rs_async_aws_core::configuration::Configuration;
use php2rs_async_aws_core::credentials::{CredentialProvider, Credentials, NullProvider};
use php2rs_async_aws_core::sts::{
    AssumeRoleRequest, AssumeRoleWithWebIdentityRequest, GetCallerIdentityRequest,
    PolicyDescriptorType, StsClient, StsCredentials, Tag,
};
use php2rs_compatibility_tools::date::DateTimeImmutable;
use php2rs_compatibility_tools::value::{Key, url, vars};

use crate::support::{assoc, s, server_lock};

fn sts(options: &[(&str, &str)], provider: Option<Box<dyn CredentialProvider>>) -> StsClient {
    let options = assoc(options.iter().map(|(name, value)| (*name, s(value))));
    let configuration = {
        let _server = server_lock();
        Configuration::create(&options).unwrap()
    };
    StsClient::new(configuration, provider, None, None).unwrap()
}

/// `getClient()`, or `None` without a server.
fn client() -> Option<StsClient> {
    let Ok(endpoint) = env::var("ASYNC_AWS_TEST_ENDPOINT") else {
        eprintln!("skipped: ASYNC_AWS_TEST_ENDPOINT is not set");
        return None;
    };
    let credentials = Credentials::new("aws_id", "aws_secret", None, None);
    Some(sts(&[("endpoint", &endpoint)], Some(Box::new(credentials))))
}

fn policy(arn: &str) -> PolicyDescriptorType {
    PolicyDescriptorType {
        arn: Some(arn.to_owned()),
    }
}

/// `assertLessThanOrEqual(new \DateTime('+5min'), $expiration)`.
fn assert_expires_in_5_minutes(credentials: Option<StsCredentials>) {
    let limit = DateTimeImmutable::new("+5min", None).unwrap();
    assert!(*credentials.unwrap().get_expiration() <= limit);
}

#[test]
fn testAssumeRole() {
    let Some(client) = client() else {
        return;
    };
    let input = AssumeRoleRequest {
        role_arn: Some("arn:aws::iam::123456789012:role/demo".to_owned()),
        role_session_name: Some("John-session".to_owned()),
        policy_arns: Some(vec![policy("arn:aws::iam::123456789012:policy/demo")]),
        policy: Some(
            r#"{"Version":"2012-10-17","Statement":[{"Sid": "Stmt1","Effect": "Allow","Action": "s3:*","Resource": "*"}]}"#
                .to_owned(),
        ),
        duration_seconds: Some(300),
        tags: Some(vec![Tag {
            key: Some("Project".to_owned()),
            value: Some("Pegasus".to_owned()),
        }]),
        transitive_tag_keys: Some(vec!["Project".to_owned(), "Cost-Center".to_owned()]),
        external_id: Some("123ABC".to_owned()),
        serial_number: Some("12345678".to_owned()),
        token_code: Some("change me".to_owned()),
        ..AssumeRoleRequest::default()
    };
    let result = client.assume_role(&input).unwrap();

    assert_expires_in_5_minutes(result.get_credentials().unwrap());
    let user = result.get_assumed_role_user().unwrap().unwrap();
    assert_eq!(
        "arn:aws:sts::000000000000:assumed-role/demo/John-session",
        user.arn
    );
    assert_eq!(Some(6), result.get_packed_policy_size().unwrap());
}

#[test]
fn testAssumeRoleWithWebIdentity() {
    let Some(client) = client() else {
        return;
    };
    let input = AssumeRoleWithWebIdentityRequest {
        role_arn: Some("arn:aws:iam::123456789012:role/FederatedWebIdentityRole".to_owned()),
        role_session_name: Some("app1".to_owned()),
        web_identity_token: Some("FooBarBaz".to_owned()),
        provider_id: Some("www.amazon.com".to_owned()),
        policy_arns: Some(vec![
            policy("arn:aws:iam::123456789012:policy/q=webidentitydemopolicy1"),
            policy("arn:aws:iam::123456789012:policy/webidentitydemopolicy2"),
        ]),
        duration_seconds: Some(300),
        ..AssumeRoleWithWebIdentityRequest::default()
    };
    let result = client.assume_role_with_web_identity(&input).unwrap();

    assert_expires_in_5_minutes(result.get_credentials().unwrap());
    let user = result.get_assumed_role_user().unwrap().unwrap();
    assert_eq!(
        "arn:aws:sts::123456789012:assumed-role/FederatedWebIdentityRole/app1",
        user.arn
    );
    assert_eq!(Some(6), result.get_packed_policy_size().unwrap());
}

#[test]
fn testGetCallerIdentity() {
    let Some(client) = client() else {
        return;
    };
    let result = client
        .get_caller_identity(&GetCallerIdentityRequest::default())
        .unwrap();
    assert!(result.get_user_id().unwrap().is_some());
    assert_eq!(
        Some("000000000000"),
        result.get_account().unwrap().as_deref()
    );
    assert_eq!(
        Some("arn:aws:iam::000000000000:root"),
        result.get_arn().unwrap().as_deref()
    );
}

fn assume_role_request(role: &str) -> AssumeRoleRequest {
    AssumeRoleRequest {
        role_arn: Some(role.to_owned()),
        role_session_name: Some(role.to_owned()),
        ..AssumeRoleRequest::default()
    }
}

#[test]
fn testNonAwsRegionWithCustomEndpoint() {
    let options = [("endpoint", "http://localhost"), ("region", "test")];
    let client = sts(&options, Some(Box::new(NullProvider)));
    let url = client
        .api()
        .presign(&assume_role_request("demo"), None)
        .unwrap();
    assert_ne!(url, "");
}

/// A region that is not recognized should be treated as "default" region.
#[test]
fn testNonAwsRegion() {
    let client = sts(&[("region", "test")], Some(Box::new(NullProvider)));
    let url = client
        .api()
        .presign(&assume_role_request("demo"), None)
        .unwrap();
    assert_ne!(url, "");
}

#[test]
fn testCustomEndpointSignature() {
    let options = [
        ("endpoint", "https://custom.acme.com"),
        ("region", "demo"),
        ("accessKeyId", "123"),
        ("accessKeySecret", "123"),
    ];
    let client = sts(&options, None);
    let url = client
        .api()
        .presign(&assume_role_request("test"), None)
        .unwrap();

    let query = url::parse_url(url.as_bytes()).unwrap().query.unwrap();
    let query = vars::parse_str(&query);
    let credential = query.get(&Key::from("X-Amz-Credential")).unwrap();
    let credential = credential.as_string().unwrap().to_string_lossy();
    assert!(credential.contains("/demo/"));
}
