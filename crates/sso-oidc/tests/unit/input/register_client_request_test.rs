//! Upstream: async-aws/sso-oidc tests/Unit/Input/RegisterClientRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_sso_oidc::input::RegisterClientRequest;

#[test]
fn testRequest() {
    let input = RegisterClientRequest {
        client_name: Some("My IDE Plugin".to_owned()),
        client_type: Some("public".to_owned()),
        scopes: Some(vec![
            "sso:account:access".to_owned(),
            "codewhisperer:completions".to_owned(),
        ]),
        redirect_uris: Some(vec!["127.0.0.1:PORT/oauth/callback".to_owned()]),
        grant_types: Some(vec![
            "authorization_code".to_owned(),
            "refresh_token".to_owned(),
        ]),
        issuer_url: Some("https://identitycenter.amazonaws.com/ssoins-1111111111111111".to_owned()),
        entitled_application_arn: Some(
            "arn:aws:sso::ACCOUNTID:application/ssoins-1111111111111111/apl-1111111111111111"
                .to_owned(),
        ),
        ..RegisterClientRequest::default()
    };
    let expected = r#"
            POST /client/register HTTP/1.0
            Content-Type: application/json
            Accept: application/json

            {
            "clientName": "My IDE Plugin",
            "clientType": "public",
            "entitledApplicationArn": "arn:aws:sso::ACCOUNTID:application\/ssoins-1111111111111111\/apl-1111111111111111",
            "grantTypes": [
                "authorization_code",
                "refresh_token"
            ],
            "issuerUrl": "https:\/\/identitycenter.amazonaws.com\/ssoins-1111111111111111",
            "redirectUris": [
                "127.0.0.1:PORT\/oauth\/callback"
            ],
            "scopes": [
                "sso:account:access",
                "codewhisperer:completions"
            ]
        }
                "#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
