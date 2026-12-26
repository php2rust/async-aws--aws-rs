//! Upstream: async-aws/ses tests/Unit/Result/GetEmailIdentityResponseTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_ses::result::GetEmailIdentityResponse;

use crate::support::response;

#[test]
#[expect(clippy::too_many_lines, reason = "one long response and its fields")]
fn testGetEmailIdentityResponse() {
    let result = GetEmailIdentityResponse::from_response(response(
        r#"{
            "IdentityType": "DOMAIN",
            "FeedbackForwardingStatus": true,
            "VerifiedForSendingStatus": true,
            "DkimAttributes": {
                "SigningEnabled": true,
                "Status": "SUCCESS",
                "Tokens": ["token1", "token2", "token3"],
                "SigningHostedZone": "us-east-1.ses.example.aws",
                "SigningAttributesOrigin": "AWS_SES",
                "NextSigningKeyLength": "RSA_2048_BIT",
                "CurrentSigningKeyLength": "RSA_1024_BIT",
                "LastKeyGenerationTimestamp": 1622505600
            },
            "MailFromAttributes": {
                "MailFromDomain": "mail.example.com",
                "MailFromDomainStatus": "SUCCESS",
                "BehaviorOnMxFailure": "USE_DEFAULT_VALUE"
            },
            "Policies": {
                "MyPolicy": "{\"Version\":\"2012-10-17\"}"
            },
            "Tags": [
                {"Key": "Owner", "Value": "async-aws"}
            ],
            "ConfigurationSetName": "my-configuration-set",
            "VerificationStatus": "SUCCESS",
            "VerificationInfo": {
                "LastCheckedTimestamp": 1622505600,
                "LastSuccessTimestamp": 1622505600,
                "ErrorType": "DNS_SERVER_ERROR",
                "SOARecord": {
                    "PrimaryNameServer": "ns1.example.com",
                    "AdminEmail": "admin.example.com",
                    "SerialNumber": 123456789
                }
            }
        }"#,
    ));

    assert_eq!(
        result.get_identity_type().unwrap().as_deref(),
        Some("DOMAIN")
    );
    assert_eq!(result.get_feedback_forwarding_status().unwrap(), Some(true));
    assert_eq!(
        result.get_verified_for_sending_status().unwrap(),
        Some(true)
    );
    let dkim_attributes = result.get_dkim_attributes().unwrap().unwrap();
    assert_eq!(dkim_attributes.get_signing_enabled(), Some(true));
    assert_eq!(dkim_attributes.get_status(), Some("SUCCESS"));
    assert_eq!(
        dkim_attributes.get_tokens(),
        vec![
            "token1".to_owned(),
            "token2".to_owned(),
            "token3".to_owned()
        ]
    );
    assert_eq!(
        dkim_attributes.get_signing_hosted_zone(),
        Some("us-east-1.ses.example.aws")
    );
    assert_eq!(
        dkim_attributes.get_signing_attributes_origin(),
        Some("AWS_SES")
    );
    assert_eq!(
        dkim_attributes.get_next_signing_key_length(),
        Some("RSA_2048_BIT")
    );
    assert_eq!(
        dkim_attributes.get_current_signing_key_length(),
        Some("RSA_1024_BIT")
    );
    assert_eq!(
        dkim_attributes
            .get_last_key_generation_timestamp()
            .unwrap()
            .get_timestamp(),
        1_622_505_600
    );
    let mail_from_attributes = result.get_mail_from_attributes().unwrap().unwrap();
    assert_eq!(
        mail_from_attributes.get_mail_from_domain(),
        "mail.example.com"
    );
    assert_eq!(
        mail_from_attributes.get_mail_from_domain_status(),
        "SUCCESS"
    );
    assert_eq!(
        mail_from_attributes.get_behavior_on_mx_failure(),
        "USE_DEFAULT_VALUE"
    );
    assert_eq!(
        result.get_policies().unwrap(),
        vec![(
            "MyPolicy".to_owned(),
            r#"{"Version":"2012-10-17"}"#.to_owned()
        )]
    );
    let tags = result.get_tags().unwrap();
    assert_eq!(tags.len(), 1);
    assert_eq!(tags[0].get_key(), "Owner");
    assert_eq!(tags[0].get_value(), "async-aws");
    assert_eq!(
        result.get_configuration_set_name().unwrap().as_deref(),
        Some("my-configuration-set")
    );
    assert_eq!(
        result.get_verification_status().unwrap().as_deref(),
        Some("SUCCESS")
    );
    let verification_info = result.get_verification_info().unwrap().unwrap();
    assert_eq!(
        verification_info
            .get_last_checked_timestamp()
            .unwrap()
            .get_timestamp(),
        1_622_505_600
    );
    assert_eq!(
        verification_info
            .get_last_success_timestamp()
            .unwrap()
            .get_timestamp(),
        1_622_505_600
    );
    assert_eq!(verification_info.get_error_type(), Some("DNS_SERVER_ERROR"));
    let soa_record = verification_info.get_soa_record().unwrap();
    assert_eq!(
        soa_record.get_primary_name_server(),
        Some("ns1.example.com")
    );
    assert_eq!(soa_record.get_admin_email(), Some("admin.example.com"));
    assert_eq!(soa_record.get_serial_number(), Some(123_456_789));
}
