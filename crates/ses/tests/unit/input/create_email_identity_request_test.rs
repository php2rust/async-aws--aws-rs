//! Upstream: async-aws/ses tests/Unit/Input/CreateEmailIdentityRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_ses::enums::{dkim_signing_attributes_origin, dkim_signing_key_length};
use php2rs_async_aws_ses::input::CreateEmailIdentityRequest;
use php2rs_async_aws_ses::value_object::{DkimSigningAttributes, Tag};

#[test]
fn testRequest() {
    let input = CreateEmailIdentityRequest {
        email_identity: Some("example.com".to_owned()),
        tags: Some(vec![Tag {
            key: "Owner".to_owned(),
            value: "async-aws".to_owned(),
        }]),
        dkim_signing_attributes: Some(DkimSigningAttributes {
            domain_signing_selector: Some("selector1".to_owned()),
            domain_signing_private_key: Some("MIIEvQIBADANBgkqhkiG9w0BAQEFAASCBKcw".to_owned()),
            next_signing_key_length: Some(dkim_signing_key_length::RSA_2048_BIT.to_owned()),
            domain_signing_attributes_origin: Some(
                dkim_signing_attributes_origin::EXTERNAL.to_owned(),
            ),
        }),
        configuration_set_name: Some("my-configuration-set".to_owned()),
        ..CreateEmailIdentityRequest::default()
    };
    let expected = r#"
            POST /v2/email/identities HTTP/1.1
            Content-Type: application/json
            Accept: application/json

            {
                "EmailIdentity": "example.com",
                "Tags": [
                    {
                        "Key": "Owner",
                        "Value": "async-aws"
                    }
                ],
                "DkimSigningAttributes": {
                    "DomainSigningSelector": "selector1",
                    "DomainSigningPrivateKey": "MIIEvQIBADANBgkqhkiG9w0BAQEFAASCBKcw",
                    "NextSigningKeyLength": "RSA_2048_BIT",
                    "DomainSigningAttributesOrigin": "EXTERNAL"
                },
                "ConfigurationSetName": "my-configuration-set"
            }
        "#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
