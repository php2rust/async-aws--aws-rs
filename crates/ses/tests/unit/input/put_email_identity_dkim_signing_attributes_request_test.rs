//! Upstream: async-aws/ses tests/Unit/Input/PutEmailIdentityDkimSigningAttributesRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_ses::enums::{dkim_signing_attributes_origin, dkim_signing_key_length};
use php2rs_async_aws_ses::input::PutEmailIdentityDkimSigningAttributesRequest;
use php2rs_async_aws_ses::value_object::DkimSigningAttributes;

#[test]
fn testRequest() {
    let input = PutEmailIdentityDkimSigningAttributesRequest {
        email_identity: Some("example.com".to_owned()),
        signing_attributes_origin: Some(dkim_signing_attributes_origin::EXTERNAL.to_owned()),
        signing_attributes: Some(DkimSigningAttributes {
            domain_signing_selector: Some("selector1".to_owned()),
            domain_signing_private_key: Some("MIIEvQIBADANBgkqhkiG9w0BAQEFAASCBKcw".to_owned()),
            next_signing_key_length: Some(dkim_signing_key_length::RSA_2048_BIT.to_owned()),
            domain_signing_attributes_origin: Some(
                dkim_signing_attributes_origin::EXTERNAL.to_owned(),
            ),
        }),
        ..PutEmailIdentityDkimSigningAttributesRequest::default()
    };
    let expected = r#"
            PUT /v2/email/identities/example.com/dkim/signing HTTP/1.1
            Content-Type: application/json
            Accept: application/json

            {
                "SigningAttributesOrigin": "EXTERNAL",
                "SigningAttributes": {
                    "DomainSigningSelector": "selector1",
                    "DomainSigningPrivateKey": "MIIEvQIBADANBgkqhkiG9w0BAQEFAASCBKcw",
                    "NextSigningKeyLength": "RSA_2048_BIT",
                    "DomainSigningAttributesOrigin": "EXTERNAL"
                }
            }
        "#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
