//! What PHP does with single sign-on (SSO) profiles, as
//! `oracle/recorders/sso_credentials.php` recorded it.
//!
//! Upstream: none

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::{env, fs, process};

use php2rs_async_aws_core::configuration::Configuration;
use php2rs_async_aws_core::credentials::{CredentialProvider as _, Credentials, IniFileProvider};
use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::test::SimpleMockedResponse;
use php2rs_async_aws_core::{Error, Shared, SharedLogger, env_var};
use php2rs_compatibility_tools::date::DateTimeImmutable;
use php2rs_compatibility_tools::hash::{Output, hash};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value, json, ops};
use php2rs_php_fig_log::{Context, ContextValue, LogLevel, LoggerInterface};
use symfony_http_client::http_client_trait::BodyCallback;
use symfony_http_client::mock_http_client::{MockHttpClient, ResponseFactory, Returned};

use crate::support::{assoc, s, server_lock};

/// The records of a run: level, message and context.
#[derive(Default)]
struct Logs(Mutex<Vec<Value>>);

impl LoggerInterface for Logs {
    fn log(&self, level: LogLevel, message: &str, context: Context) {
        let context = context.into_iter().map(|(name, value)| {
            let value = match value {
                ContextValue::String(text) => s(&text),
                ContextValue::Exception(error) => s(&error.to_string()),
                ContextValue::Value(value) => value,
            };
            (name, value)
        });
        let mut array = PhpArray::new();
        for (name, value) in context {
            array.insert(Key::from(name.as_str()), value);
        }
        let record = [s(level.as_str()), s(message), Value::Array(array)];
        self.0
            .lock()
            .unwrap()
            .push(Value::Array(PhpArray::list(record)));
    }
}

/// The home directory in the recording.
const HOME: &str = concat!("{", "home}");

fn now() -> i64 {
    DateTimeImmutable::now().get_timestamp()
}

/// `{+60}` as the date in 60 seconds.
fn dated(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, seconds, after)) = placeholder(rest) {
        out.push_str(before);
        let date = DateTimeImmutable::now().set_timestamp(now() + seconds);
        out.push_str(&date.format("Y-m-d\\TH:i:sP"));
        rest = after;
    }
    out + rest
}

fn placeholder(text: &str) -> Option<(&str, i64, &str)> {
    let start = text.find("{+").or_else(|| text.find("{-"))?;
    let end = start + text[start..].find('}')?;
    let seconds = text[start + 1..end].parse().unwrap();
    Some((&text[..start], seconds, &text[end + 1..]))
}

/// Whether `actual` is `expected` with a date for its placeholder, to
/// some seconds.
fn is_dated(expected: &str, actual: &str) -> bool {
    let Some((before, seconds, after)) = placeholder(expected) else {
        return expected == actual;
    };
    let date = actual
        .strip_prefix(before)
        .and_then(|rest| rest.strip_suffix(after));
    date.and_then(|date| DateTimeImmutable::new(date, None).ok())
        .is_some_and(|date| (date.get_timestamp() - now() - seconds).abs() < 30)
}

struct Case<'a> {
    case: &'a PhpArray,
    home: &'a Path,
}

impl Case<'_> {
    fn get(&self, name: &str) -> &Value {
        self.case.get(&Key::from(name)).unwrap()
    }

    fn array(&self, name: &str) -> &PhpArray {
        let Value::Array(array) = self.get(name) else {
            panic!("{name} is no array");
        };
        array
    }

    fn text(&self, name: &str) -> String {
        text(self.get(name))
    }

    fn cache_file(&self, name: &str) -> PathBuf {
        let digest = hash(b"sha1", name.as_bytes(), Output::Hex).unwrap();
        let file = format!("{}.json", String::from_utf8_lossy(digest.as_bytes()));
        self.home.join(".aws/sso/cache").join(file)
    }

    fn write(&self) {
        fs::create_dir_all(self.home.join(".aws/sso/cache")).unwrap();
        fs::write(self.home.join("config"), self.text("ini")).unwrap();
        for (name, content) in self.array("files").iter() {
            let name = String::from_utf8(name.bytes().to_vec()).unwrap();
            fs::write(self.cache_file(&name), dated(&text(content))).unwrap();
        }
    }

    /// The client, and the requests that it gets.
    fn client(&self) -> (MockHttpClient, Shared<Mutex<Vec<Value>>>) {
        let answers = Mutex::new(self.array("answers").values().cloned().collect::<Vec<_>>());
        let requests = Shared::new(Mutex::new(Vec::new()));
        let sent = requests.clone();
        let factory = ResponseFactory::callback(move |method, url, options| {
            let url = String::from_utf8_lossy(url);
            let headers = headers(options);
            let body = body(options);
            let request = [s(method), s(&url), Value::Array(headers), s(&body)];
            sent.lock()
                .unwrap()
                .push(Value::Array(PhpArray::list(request)));
            let Value::Array(answer) = answers.lock().unwrap().remove(0) else {
                panic!("an answer is a list");
            };
            let status = ops::to_int(answer.get(&Key::Int(0)).unwrap());
            let content = text(answer.get(&Key::Int(1)).unwrap());
            let response = SimpleMockedResponse::new(&content, &[], status);
            Ok(Returned::from(response.mock()))
        });
        (MockHttpClient::new(factory, None), requests)
    }

    fn replay(&self) {
        let name = self.text("name");
        self.write();
        let logs = Shared::new(Logs::default());
        let logger: SharedLogger = logs.clone();
        let (client, requests) = self.client();
        let config = self.home.join("config");
        let profile = self.text("profile");
        let configuration = Configuration::from_options([
            ("sharedConfigFile", config.to_str()),
            ("sharedCredentialsFile", Some("/does/not/exist")),
            ("profile", Some(profile.as_str())),
        ]);
        let provider = IniFileProvider::new(Some(logger), None, Some(Shared::new(client)));
        let result = provider.get_credentials(&configuration);

        self.check_result(&name, &result);
        let logs = Value::Array(PhpArray::list(logs.0.lock().unwrap().clone()));
        assert_eq!(self.expected_logs(), to_json(&logs), "{name}: logs");
        let requests = Value::Array(PhpArray::list(requests.lock().unwrap().clone()));
        assert_eq!(
            to_json(self.get("requests")),
            to_json(&requests),
            "{name}: requests"
        );
        for (file, expected) in self.array("after").iter() {
            let file = String::from_utf8(file.bytes().to_vec()).unwrap();
            let actual = fs::read_to_string(self.cache_file(&file)).unwrap();
            assert!(is_dated(&text(expected), &actual), "{name}: {actual}");
        }
    }

    fn check_result(&self, name: &str, result: &Result<Option<Credentials>>) {
        match result {
            Ok(credentials) => {
                let credentials = credentials.as_ref().map_or(Value::Null, |credentials| {
                    let expires = credentials.get_expire_date().unwrap().get_timestamp();
                    Value::Array(PhpArray::list([
                        s(credentials.get_access_key_id()),
                        s(credentials.get_secret_key()),
                        s(credentials.get_session_token().unwrap()),
                        Value::Int(expires),
                    ]))
                });
                let expected = to_json(self.get("credentials"));
                assert_eq!(expected, to_json(&credentials), "{name}: credentials");
            }
            Err(error) => {
                let thrown = self.array("throws");
                let message = text(thrown.get(&Key::from("message")).unwrap());
                assert!(error.to_string().ends_with(&message), "{name}: {error}");
                let class = text(thrown.get(&Key::from("class")).unwrap());
                if class.starts_with("AsyncAws") {
                    assert_eq!(class, Error::class(error), "{name}: class");
                }
            }
        }
    }

    /// The logs, with the message of an exception in its place and the
    /// path of this run.
    fn expected_logs(&self) -> String {
        let logs = self.array("logs").values().map(|record| {
            let Value::Array(record) = record else {
                panic!("a record is a list");
            };
            let Some(Value::Array(context)) = record.get(&Key::Int(2)) else {
                panic!("a context is an array");
            };
            let context = context.iter().map(|(key, value)| {
                let value = match value {
                    Value::Array(exception) => exception.get(&Key::from("message")).unwrap(),
                    value => value,
                };
                let home = self.home.to_str().unwrap();
                (key.clone(), s(&text(value).replace(HOME, home)))
            });
            let mut array = PhpArray::new();
            for (key, value) in context {
                array.insert(key, value);
            }
            let level = record.get(&Key::Int(0)).unwrap().clone();
            let message = record.get(&Key::Int(1)).unwrap().clone();
            Value::Array(PhpArray::list([level, message, Value::Array(array)]))
        });
        to_json(&Value::Array(PhpArray::list(logs)))
    }
}

fn text(value: &Value) -> String {
    value
        .to_php_string()
        .unwrap()
        .to_string_lossy()
        .into_owned()
}

fn to_json(value: &Value) -> String {
    json::encode(value, 0, 512).unwrap().json.unwrap()
}

/// The headers by their lower-case names, but for those of the client.
fn headers(options: &PhpArray) -> PhpArray {
    let Some(Value::Array(headers)) = options.get(&Key::from("headers")) else {
        panic!("a request has headers");
    };
    let mut headers: Vec<(String, String)> = headers
        .values()
        .map(|header| {
            let header = text(header);
            let (name, value) = header.split_once(": ").unwrap_or((&header, ""));
            (name.to_lowercase(), value.to_owned())
        })
        .filter(|(name, _)| {
            !["user-agent", "accept-encoding", "content-length"].contains(&name.as_str())
        })
        .collect();
    headers.sort();
    assoc(
        headers
            .iter()
            .map(|(name, value)| (name.as_str(), s(value))),
    )
}

/// The body, which is empty for a `GET`.
fn body(options: &PhpArray) -> String {
    match options.get(&Key::from("body")) {
        None => String::new(),
        Some(Value::Object(object)) => {
            let callback = object.downcast_ref::<BodyCallback>().unwrap();
            let mut content = Vec::new();
            loop {
                let piece = callback.read(16372).unwrap();
                if piece.is_empty() {
                    return String::from_utf8(content).unwrap();
                }
                content.extend(piece);
            }
        }
        Some(body) => text(body),
    }
}

fn recording() -> PhpArray {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/sso_credentials.json");
    match json::decode_assoc(&fs::read(file).unwrap(), 512, false).unwrap() {
        Value::Array(cases) => cases,
        value => panic!("{value:?}"),
    }
}

#[test]
fn does_what_php_does_with_sso_profiles() {
    let _server = server_lock();
    let home = env::temp_dir().join(format!("php2rs-async-aws-sso-{}", process::id()));
    env_var::set_server("HOME", home.to_str().unwrap());
    let cases = recording();
    for case in cases.values() {
        let Value::Array(case) = case else {
            panic!("a case is an array");
        };
        let case = Case { case, home: &home };
        case.replay();
        fs::remove_dir_all(&home).unwrap();
    }
    env_var::unset_server("HOME");
    assert_eq!(43, cases.len());
}
