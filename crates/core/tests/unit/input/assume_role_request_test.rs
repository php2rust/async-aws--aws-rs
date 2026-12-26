//! Upstream: async-aws/core tests/Unit/Input/AssumeRoleRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::sts::{AssumeRoleRequest, PolicyDescriptorType, Tag};
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;

fn policy(arn: &str) -> PolicyDescriptorType {
    PolicyDescriptorType {
        arn: Some(arn.to_owned()),
    }
}

fn tag(key: &str, value: &str) -> Tag {
    Tag {
        key: Some(key.to_owned()),
        value: Some(value.to_owned()),
    }
}

#[test]
fn testRequest() {
    let input = AssumeRoleRequest {
        role_arn: Some("arn:aws::iam::123456789012:role/demo".to_owned()),
        role_session_name: Some("John-session".to_owned()),
        policy_arns: Some(vec![
            policy("arn:aws:iam::123456789012:policy/demopolicy1"),
            policy("arn:aws:iam::123456789012:policy/demopolicy2"),
        ]),
        policy: Some(r#"{"Version":"2012-10-17","Statement":[{"Sid": "Stmt1","Effect": "Allow","Action": "s3:*","Resource": "*"}]}"#.to_owned()),
        duration_seconds: Some(1800),
        tags: Some(vec![
            tag("Project", "Pegasus"),
            tag("Team", "Engineering"),
            tag("Cost-Center", "12345"),
        ]),
        transitive_tag_keys: Some(vec!["Project".to_owned(), "Cost-Center".to_owned()]),
        external_id: Some("123ABC".to_owned()),
        ..AssumeRoleRequest::default()
    };

    // See https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html
    let expected = "
            POST / HTTP/1.0
            Content-Type: application/x-www-form-urlencoded

            Action=AssumeRole
            &Version=2011-06-15
            &RoleArn=arn%3Aaws%3A%3Aiam%3A%3A123456789012%3Arole%2Fdemo
            &RoleSessionName=John-session
            &PolicyArns.member.1.arn=arn%3Aaws%3Aiam%3A%3A123456789012%3Apolicy%2Fdemopolicy1
            &PolicyArns.member.2.arn=arn%3Aaws%3Aiam%3A%3A123456789012%3Apolicy%2Fdemopolicy2
            &Policy=%7B%22Version%22%3A%222012-10-17%22%2C%22Statement%22%3A%5B%7B%22Sid%22%3A+%22Stmt1%22%2C%22Effect%22%3A+%22Allow%22%2C%22Action%22%3A+%22s3%3A%2A%22%2C%22Resource%22%3A+%22%2A%22%7D%5D%7D
            &DurationSeconds=1800
            &Tags.member.1.Key=Project
            &Tags.member.1.Value=Pegasus
            &Tags.member.2.Key=Team
            &Tags.member.2.Value=Engineering
            &Tags.member.3.Key=Cost-Center
            &Tags.member.3.Value=12345
            &TransitiveTagKeys.member.1=Project
            &TransitiveTagKeys.member.2=Cost-Center
            &ExternalId=123ABC
        ";
    assert_request_equals_http_request(expected, &input.request().unwrap());
}
