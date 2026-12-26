//! Upstream: async-aws/ses tests/Unit/Input/SendEmailRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_ses::input::SendEmailRequest;
use php2rs_async_aws_ses::value_object::{Body, Content, Destination, EmailContent, Message};

#[test]
fn testRequest() {
    let input = SendEmailRequest {
        from_email_address: Some("jeremy@derusse.com".to_owned()),
        destination: Some(Destination {
            to_addresses: Some(vec![
                "recipient1@example.com".to_owned(),
                "recipient2@example.com".to_owned(),
            ]),
            cc_addresses: Some(vec!["recipient3@example.com".to_owned()]),
            bcc_addresses: Some(Vec::new()),
        }),
        reply_to_addresses: Some(Vec::new()),
        content: Some(EmailContent {
            simple: Some(Message {
                subject: Content::with_charset("Test email", "UTF-8"),
                body: Body {
                    text: Some(Content::with_charset(
                        "This is the message body in text format.",
                        "UTF-8",
                    )),
                    html: Some(Content::with_charset(
                        r#"This message body contains HTML formatting. It can, for example, contain links like this one: <a class="ulink" href="http://docs.aws.amazon.com/ses/latest/DeveloperGuide" target="_blank">Amazon SES Developer Guide</a>."#,
                        "UTF-8",
                    )),
                },
                headers: None,
                ..Message::default()
            }),
            ..EmailContent::default()
        }),
        ..SendEmailRequest::default()
    };

    // see example-1.json from SDK
    let expected = r#"
        POST /v2/email/outbound-emails HTTP/1.0
        Content-type: application/json
        Accept: application/json

        {
            "FromEmailAddress": "jeremy@derusse.com",
            "Destination": {
                "ToAddresses": [
                    "recipient1@example.com",
                    "recipient2@example.com"
                ],
                "CcAddresses": [
                    "recipient3@example.com"
                ],
                "BccAddresses": []
            },
            "ReplyToAddresses": [],
            "Content": {
                "Simple": {
                    "Subject": {
                        "Data": "Test email",
                        "Charset": "UTF-8"
                    },
                    "Body": {
                        "Text": {
                            "Data": "This is the message body in text format.",
                            "Charset": "UTF-8"
                        },
                        "Html": {
                            "Data": "This message body contains HTML formatting. It can, for example, contain links like this one: <a class=\"ulink\" href=\"http:\/\/docs.aws.amazon.com\/ses\/latest\/DeveloperGuide\" target=\"_blank\">Amazon SES Developer Guide<\/a>.",
                            "Charset": "UTF-8"
                        }
                    }
                }
            }
        }
    "#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
