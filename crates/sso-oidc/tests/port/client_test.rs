//! The endpoints, the messages and the exceptions of the client, as
//! `oracle/recorders/sso_clients.php` recorded them.
//!
//! Upstream: none

use std::fs;
use std::path::Path;
use std::sync::Mutex;

use php2rs_async_aws_core::Shared;
use php2rs_async_aws_core::configuration::Configuration;
use php2rs_async_aws_core::credentials::Credentials;
use php2rs_async_aws_core::exception::{Error, HttpException, Result};
use php2rs_async_aws_core::test::SimpleMockedResponse;
use php2rs_async_aws_sso_oidc::input::{
    CreateTokenRequest, RegisterClientRequest, StartDeviceAuthorizationRequest,
};
use php2rs_async_aws_sso_oidc::{SsoOidcClient, exception};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value, json, ops};
use symfony_http_client::http_client_trait::BodyCallback;
use symfony_http_client::mock_http_client::{MockHttpClient, ResponseFactory, Returned};

/// The rows of one table of the recording.
fn rows(name: &str) -> Vec<Vec<Value>> {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/client.json");
    let recording = json::decode_assoc(&fs::read(file).unwrap(), 512, false).unwrap();
    let list = |value: &Value| match value {
        Value::Array(array) => array.values().cloned().collect::<Vec<_>>(),
        value => panic!("no list: {value:?}"),
    };
    let Value::Array(tables) = &recording else {
        panic!("no tables");
    };
    let table = tables.get(&Key::from(name)).unwrap();
    list(table).iter().map(list).collect()
}

fn text(value: &Value) -> Option<String> {
    let text = value.to_php_string().unwrap();
    (!matches!(value, Value::Null)).then(|| text.to_string_lossy().into_owned())
}

/// The client with keys, whose requests get the answer of `factory`.
fn client(factory: ResponseFactory) -> SsoOidcClient {
    SsoOidcClient::new(
        Configuration::create(&PhpArray::new()).unwrap(),
        Some(Box::new(Credentials::new("k", "s", None, None))),
        Some(Shared::new(MockHttpClient::new(factory, None))),
        None,
    )
    .unwrap()
}

/// Calls an operation with the first `count` fields of the recorder.
fn call(client: &SsoOidcClient, operation: &str, region: Option<String>, count: i64) -> Result<()> {
    let field = |index: i64, value: &str| (index < count).then(|| value.to_owned());
    match operation {
        "createToken" => client
            .create_token(&CreateTokenRequest {
                region,
                client_id: field(0, "i"),
                client_secret: field(1, "s"),
                grant_type: field(2, "g"),
                ..CreateTokenRequest::default()
            })
            .and_then(|result| result.base().resolve(None)),
        "registerClient" => client
            .register_client(&RegisterClientRequest {
                region,
                client_name: field(0, "n"),
                client_type: field(1, "public"),
                ..RegisterClientRequest::default()
            })
            .and_then(|result| result.base().resolve(None)),
        "startDeviceAuthorization" => client
            .start_device_authorization(&StartDeviceAuthorizationRequest {
                region,
                client_id: field(0, "i"),
                client_secret: field(1, "s"),
                start_url: field(2, "u/é"),
            })
            .and_then(|result| result.base().resolve(None)),
        _ => panic!("{operation}"),
    }
    .map(drop)
}

/// What the HTTP client gets: method, URL, scope of the signature, body.
fn sent(options: &PhpArray, method: &str, url: &[u8]) -> [Option<String>; 4] {
    let Some(Value::Array(headers)) = options.get(&Key::from("headers")) else {
        panic!("no headers");
    };
    let scope = headers.values().filter_map(text).find_map(|header| {
        let (_, scope) = header.split_once("Credential=k/")?;
        let (scope, _) = scope.split_once(',')?;
        Some(scope.split_once('/')?.1.to_owned())
    });
    let body = options.get(&Key::from("body")).map(|body| match body {
        Value::Object(object) => {
            let callback = object.downcast_ref::<BodyCallback>().unwrap();
            String::from_utf8(callback.read(16372).unwrap()).unwrap()
        }
        body => text(body).unwrap(),
    });
    let url = String::from_utf8_lossy(url).into_owned();
    [
        Some(method.to_owned()),
        Some(url),
        scope,
        Some(body.unwrap_or_default()),
    ]
}

#[test]
fn sends_the_requests_of_php() {
    let rows = rows("endpoints");
    for row in &rows {
        let requests = Shared::new(Mutex::new(Vec::new()));
        let seen = requests.clone();
        let client = client(ResponseFactory::callback(move |method, url, options| {
            seen.lock().unwrap().push(sent(options, method, url));
            let response = SimpleMockedResponse::new("{}", &[], 200);
            Ok(Returned::from(response.mock()))
        }));
        call(&client, &text(&row[1]).unwrap(), text(&row[0]), i64::MAX).unwrap();
        let expected = [&row[2], &row[3], &row[4], &row[5]].map(text);
        assert_eq!(*requests.lock().unwrap(), [expected]);
    }
    assert_eq!(rows.len(), 21);
}

#[test]
fn refuses_what_php_refuses() {
    let rows = rows("messages");
    for row in &rows {
        let client = client(ResponseFactory::None);
        let count = ops::to_int(&row[1]);
        let error = call(&client, &text(&row[0]).unwrap(), None, count).unwrap_err();
        let actual = [error.class(), error.get_message()].map(|text| Some(text.to_owned()));
        assert_eq!(actual, [&row[2], &row[3]].map(text));
    }
    assert_eq!(rows.len(), 8);
}

/// `getError()`, `getError_description()` and `getReason()` of the classes
/// that have them: all but those of the core.
fn fields(error: &HttpException) -> [Option<String>; 3] {
    if error.class().starts_with("AsyncAws\\Core") {
        return [None, None, None];
    }
    [
        exception::error(error),
        exception::error_description(error),
        exception::reason(error),
    ]
}

#[test]
fn gives_the_exceptions_of_php() {
    let rows = rows("errors");
    for row in &rows {
        let code = text(&row[1]).unwrap();
        let response = SimpleMockedResponse::new(
            &text(&row[3]).unwrap(),
            &[("x-amzn-errortype", &[&code])],
            ops::to_int(&row[2]),
        );
        let client = client(ResponseFactory::response(response.mock()));
        let operation = text(&row[0]).unwrap();
        let error = call(&client, &operation, None, i64::MAX).unwrap_err();
        let Error::Http(error) = error else {
            panic!("{error}");
        };
        let own = |text: Option<&str>| text.map(str::to_owned);
        let actual = [
            own(Some(error.class())),
            own(error.get_aws_code()),
            own(error.get_aws_message()),
        ];
        let expected = [&row[4], &row[5], &row[6]].map(text);
        assert_eq!(actual, expected, "{operation}: {code}");
        let expected = [&row[7], &row[8], &row[9]].map(text);
        assert_eq!(fields(&error), expected, "{operation}: {code}");
    }
    assert_eq!(rows.len(), 60);
}
