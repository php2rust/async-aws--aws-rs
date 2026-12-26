//! Upstream: async-aws/ses tests/Unit/SesClientTest.php

use std::str;

use php2rs_async_aws_core::abstract_api::ApiDefinition as _;
use php2rs_async_aws_core::configuration::Configuration;
use php2rs_async_aws_core::credentials::NullProvider;
use php2rs_async_aws_core::{Shared, stream};
use php2rs_async_aws_ses::SesClient;
use php2rs_async_aws_ses::enums::dkim_signing_attributes_origin;
use php2rs_async_aws_ses::input::{
    CreateEmailIdentityRequest, GetEmailIdentityRequest, GetSuppressedDestinationRequest,
    PutEmailIdentityDkimSigningAttributesRequest, SendEmailRequest,
};
use php2rs_async_aws_ses::ses_client::SesDefinition;
use php2rs_async_aws_ses::value_object::{
    Body, Content, Destination, EmailContent, Message, RawMessage, Template,
};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value, json};
use symfony_http_client::mock_http_client::{MockHttpClient, ResponseFactory};
use symfony_http_client::response::mock_response::MockResponse;

use crate::support::client;

fn change_me() -> String {
    "change me".to_owned()
}

fn change_me_content() -> Content {
    Content::with_charset(change_me(), change_me())
}

/// `new SesClient($options, new NullProvider(), $httpClient)` with a
/// callback that answers every request.
fn client_with(options: &[(&str, &str)], factory: ResponseFactory) -> SesClient {
    let mut configuration = PhpArray::new();
    for (name, value) in options {
        configuration.insert(*name, Value::from(*value));
    }
    SesClient::new(
        Configuration::create(&configuration).unwrap(),
        Some(Box::new(NullProvider)),
        Some(Shared::new(MockHttpClient::new(factory, None))),
        None,
    )
    .unwrap()
}

/// The `SendEmailRequest` of `testSendMessage`.
fn hello_request(from: &str) -> SendEmailRequest {
    SendEmailRequest {
        from_email_address: Some(from.to_owned()),
        destination: Some(Destination {
            to_addresses: Some(vec!["tobias.nyholm@gmail.com".to_owned()]),
            ..Destination::default()
        }),
        content: Some(EmailContent {
            simple: Some(Message {
                subject: Content::new("Hello!"),
                body: Body {
                    text: Some(Content::new("Hello There!")),
                    html: None,
                },
                headers: None,
                ..Message::default()
            }),
            ..EmailContent::default()
        }),
        ..SendEmailRequest::default()
    }
}

/// `$data[$a][$b]...` as a string.
fn path<'a>(data: &'a Value, keys: &[&str]) -> Option<&'a str> {
    let mut value = data;
    for key in keys {
        let Value::Array(array) = value else {
            return None;
        };
        value = array.get(&Key::from(*key))?;
    }
    match value {
        Value::String(text) => str::from_utf8(text.as_bytes()).ok(),
        _ => None,
    }
}

#[test]
fn testSendEmail() {
    let input = SendEmailRequest {
        destination: Some(Destination {
            to_addresses: Some(vec![change_me()]),
            cc_addresses: Some(vec![change_me()]),
            bcc_addresses: Some(vec![change_me()]),
        }),
        content: Some(EmailContent {
            simple: Some(Message {
                subject: change_me_content(),
                body: Body {
                    text: Some(change_me_content()),
                    html: Some(change_me_content()),
                },
                headers: None,
                ..Message::default()
            }),
            raw: Some(RawMessage {
                data: change_me().into_bytes(),
            }),
            template: Some(Template {
                template_arn: Some(change_me()),
                template_data: Some(change_me()),
                ..Template::default()
            }),
        }),
        ..SendEmailRequest::default()
    };
    let result = client().send_email(&input).unwrap();

    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testSendMessage() {
    let factory = ResponseFactory::callback(|method, url, options| {
        assert_eq!(method, "POST");
        assert!(url.starts_with(b"https://email.eu-west-1.amazonaws.com:8984/"));
        let body = match options.get(&Key::from("body")) {
            Some(Value::String(body)) => body.as_bytes().to_vec(),
            _ => Vec::new(),
        };
        let body = stream::create(Some(&body)).stringify().unwrap();
        let content = json::decode_assoc(&body, 512, false).unwrap();
        assert_eq!(
            path(&content, &["Content", "Simple", "Subject", "Data"]),
            Some("Hello!")
        );
        let Some(Value::Array(destination)) = (match &content {
            Value::Array(content) => content.get(&Key::from("Destination")),
            _ => None,
        }) else {
            panic!("no Destination");
        };
        let to = destination
            .get(&Key::from("ToAddresses"))
            .and_then(|to| match to {
                Value::Array(to) => to.values().next().cloned(),
                _ => None,
            });
        assert_eq!(to, Some(Value::from("tobias.nyholm@gmail.com")));
        assert_eq!(path(&content, &["FromEmailAddress"]), Some("foo@test.se"));
        assert_eq!(
            path(&content, &["Content", "Simple", "Body", "Text", "Data"]),
            Some("Hello There!")
        );

        let mut info = PhpArray::new();
        info.insert("http_code", Value::Int(200));
        Ok(MockResponse::new(r#"{"MessageId":"foobar"}"#, info).into())
    });
    let ses = client_with(
        &[("endpoint", "https://email.eu-west-1.amazonaws.com:8984")],
        factory,
    );

    let result = ses.send_email(&hello_request("foo@test.se")).unwrap();

    assert_eq!(result.get_message_id().unwrap().as_deref(), Some("foobar"));
}

#[test]
fn testSendThrowsForErrorResponse() {
    let factory = ResponseFactory::callback(|_, _, _| {
        let mut info = PhpArray::new();
        info.insert("http_code", Value::Int(400));
        Ok(MockResponse::new(r#"{"message":"Missing final '@domain'"}"#, info).into())
    });
    let ses = client_with(&[], factory);

    // no @test.se
    let result = ses.send_email(&hello_request("foo")).unwrap();

    let error = result.base().resolve(None).unwrap_err();
    assert!(error.is_a("AsyncAws\\Core\\Exception\\Http\\ClientException"));
    assert!(error.get_message().contains("HTTP 400 returned"));
}

/// Make sure that `SignService` is "ses".
#[test]
fn testSignService() {
    let data = SesDefinition
        .get_endpoint_metadata(Some("eu-central-1"))
        .unwrap();

    assert_eq!(data.sign_service, "ses");
}

#[test]
fn testCreateEmailIdentity() {
    let input = CreateEmailIdentityRequest {
        email_identity: Some("example.com".to_owned()),
        ..CreateEmailIdentityRequest::default()
    };
    let result = client().create_email_identity(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testGetEmailIdentity() {
    let input = GetEmailIdentityRequest {
        email_identity: Some("example.com".to_owned()),
        ..GetEmailIdentityRequest::default()
    };
    let result = client().get_email_identity(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testGetSuppressedDestination() {
    let input = GetSuppressedDestinationRequest {
        email_address: Some("test@example.org".to_owned()),
        ..GetSuppressedDestinationRequest::default()
    };
    let result = client().get_suppressed_destination(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testPutEmailIdentityDkimSigningAttributes() {
    let input = PutEmailIdentityDkimSigningAttributesRequest {
        email_identity: Some("example.com".to_owned()),
        signing_attributes_origin: Some(dkim_signing_attributes_origin::AWS_SES.to_owned()),
        ..PutEmailIdentityDkimSigningAttributesRequest::default()
    };
    let result = client()
        .put_email_identity_dkim_signing_attributes(&input)
        .unwrap();
    assert!(!result.base().info().unwrap().resolved);
}
