//! Upstream: async-aws/core tests/Unit/Test/ResultMockFactoryTest.php
//!
//! `testCreateWithInvalidParameters` and `testCreateWithInvalidClass` do
//! not compile in Rust: the data is the result's own struct, and only
//! results implement `MockableResult`.

use php2rs_async_aws_core::exception::{HttpKind, Result};
use php2rs_async_aws_core::result::{LazyResult, MockableResult, ResultBase};
use php2rs_async_aws_core::sts::{AssumeRoleData, AssumeRoleResponse};
use php2rs_async_aws_core::test::ResultMockFactory;
use php2rs_compatibility_tools::value::Value;

/// tests/Resources/ExampleResponse.php: a result with a property of each
/// type.
#[derive(Debug)]
struct ExampleResponse(LazyResult<ExampleData>);

#[derive(Debug, Default)]
struct ExampleData {
    int: i64,
    float: f64,
    bool: bool,
    array: Vec<String>,
    string: String,
}

impl ExampleResponse {
    fn data(&self) -> Result<&ExampleData> {
        self.0.data(|_| Ok(ExampleData::default()))
    }
}

impl MockableResult for ExampleResponse {
    type Data = ExampleData;

    const CLASS: &'static str = "AsyncAws\\Core\\Tests\\Resources\\ExampleResponse";

    fn from_lazy(lazy: LazyResult<ExampleData>) -> Self {
        Self(lazy)
    }
}

#[test]
fn testCreate() {
    let result = ResultMockFactory::create::<AssumeRoleResponse>(AssumeRoleData {
        packed_policy_size: Some(342),
        ..AssumeRoleData::default()
    });
    assert!(result.get_assumed_role_user().unwrap().is_none());
    assert_eq!(Some(342), result.get_packed_policy_size().unwrap());
}

#[test]
fn testCreateAndFillEmptyParams() {
    let result = ResultMockFactory::create::<ExampleResponse>(ExampleData::default());
    let data = result.data().unwrap();
    assert_eq!(0, data.int);
    assert_eq!(Vec::<String>::new(), data.array);
    assert!(!data.bool);
    assert!(data.float.abs() < f64::EPSILON);
    assert_eq!("", data.string);
}

#[test]
fn testCreateWithResult() {
    let result = ResultMockFactory::create::<ResultBase>(());
    assert!(result.info().unwrap().resolved);
}

#[test]
fn testCallToResolveDontFail() {
    let result = ResultMockFactory::create::<ResultBase>(());
    assert!(result.resolve(None).unwrap());
}

#[test]
fn testCreateFailing() {
    let result = ResultMockFactory::create_failing::<ResultBase>(400, Some("Boom"), &[]).unwrap();
    let error = result.resolve(None).unwrap_err();
    let exception = error.as_http().unwrap();
    assert_eq!(HttpKind::Client, exception.kind());
    assert_eq!(400, exception.get_code());
    let message = exception.get_message();
    let start = message
        .find("HTTP 400 returned for \"http://localhost/\".")
        .unwrap();
    assert!(message[start..].contains("Boom"));
}

#[test]
fn testCreateFailingWithAdditionalTypeContent() {
    let result = ResultMockFactory::create_failing::<ResultBase>(
        400,
        Some("Boom"),
        &[(
            "__type",
            Value::from("com.amazonaws.dynamodb.v20120810#ResourceNotFoundException"),
        )],
    )
    .unwrap();
    let error = result.resolve(None).unwrap_err();
    let exception = error.as_http().expect("ClientException should be thrown");
    assert_eq!(HttpKind::Client, exception.kind());
    assert_eq!(Some("ResourceNotFoundException"), exception.get_aws_code());
}
