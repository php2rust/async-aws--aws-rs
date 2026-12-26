//! Upstream: async-aws/core tests/Unit/ResultTest.php

use php2rs_async_aws_core::exception::{Error, HttpKind};
use php2rs_async_aws_core::result::ResultBase;
use php2rs_async_aws_core::test::SimpleMockedResponse;
use php2rs_async_aws_core::xml;
use php2rs_compatibility_tools::value;
use php2rs_compatibility_tools::value::ops;

use crate::support::{response, responses};

/// Whether `error` is a `ClientException`.
fn is_client_exception(error: &Error) -> bool {
    error
        .as_http()
        .is_some_and(|exception| exception.kind() == HttpKind::Client)
}

/// Asserts the logic generated in `PopulateResultXml` takes care of XML
/// fields: the reader of `xml.rs` stands in for `SimpleXMLElement`.
#[test]
fn testPopulateResultXml() {
    let content = "
<Root>
    <String>Foo</String>
    <EmptyString></EmptyString>
    <Int>1337</Int>
    <EmptyInt>O</EmptyInt>
    <BoolTrue>true</BoolTrue>
    <BoolFalse>false</BoolFalse>
    <Object>
        <Sub></Sub>
    </Object>
    <EmptyObject/>
</Root>";
    let document = xml::parse(content.as_bytes()).unwrap();
    let data = xml::Element::root(&document);
    assert!(data.child("String").node().is_some());
    assert_eq!("Foo", data.child("String").text());
    assert!(data.child("EmptyString").node().is_some());
    assert_eq!("", data.child("EmptyString").text());
    assert!(data.child("Int").node().is_some());
    assert_eq!(
        1337,
        ops::to_int(&value::Value::from(data.child("Int").text()))
    );
    assert!(data.child("EmptyInt").node().is_some());
    assert_eq!(
        0,
        ops::to_int(&value::Value::from(data.child("EmptyInt").text()))
    );
    assert!(data.child("BoolTrue").node().is_some());
    assert_eq!("true", data.child("BoolTrue").text());
    assert!(data.child("BoolFalse").node().is_some());
    assert!(data.child("BoolFalse").text() != "true");
    assert!(data.child("Object").node().is_some());
    assert!(data.child("EmptyObject").node().is_some());
    assert!(data.child("DoesNotExists").node().is_none());
}

/// PHP throws from `__destruct()` when the result goes away: the Rust
/// result gives that error from `destruct()`.
#[test]
fn testThrowExceptionDestruct() {
    let result = ResultBase::new(response("Bad request", 400));
    let error = result.destruct().unwrap_err();
    assert!(is_client_exception(&error));
}

#[test]
fn testThrowExceptionOnlyOnce() {
    let result = ResultBase::new(response("Bad request", 400));
    let error = result.resolve(None).unwrap_err();
    assert!(is_client_exception(&error));

    // This should not be an exception.
    assert!(
        result.destruct().is_ok(),
        "A resolved result should not throw exception on destruct."
    );
}

#[test]
fn testWait() {
    let mocked: Vec<_> = (0..10)
        .map(|_| SimpleMockedResponse::new("OK", &[], 200))
        .collect();
    let results: Vec<ResultBase> = responses(&mocked)
        .into_iter()
        .map(ResultBase::new)
        .collect();
    let indexed: Vec<(usize, &ResultBase)> = results.iter().enumerate().collect();
    let mut counter = 0;
    for index in ResultBase::wait(&indexed, None, false).unwrap() {
        let info = results[index].info().unwrap();
        assert!(info.resolved);
        assert!(!info.body_downloaded);
        counter += 1;
    }
    assert_eq!(10, counter);
}

#[test]
fn testWaitWithMixException() {
    let mut results = responses(&[
        SimpleMockedResponse::new("Bad request", &[], 400),
        SimpleMockedResponse::new("OK", &[], 200),
    ])
    .into_iter()
    .map(ResultBase::new);
    let (failing, passing) = (results.next().unwrap(), results.next().unwrap());
    let mut counter = 0;
    for result in
        ResultBase::wait(&[(&failing, &failing), (&passing, &passing)], None, false).unwrap()
    {
        assert!(result.info().unwrap().resolved);
        counter += 1;
    }
    assert_eq!(2, counter);
    assert!(failing.resolve(None).unwrap_err().as_http().is_some());
}

#[test]
fn testWaitWithExceptionOnDestruct() {
    let result = ResultBase::new(response("Bad request", 400));
    for r in ResultBase::wait(&[(&result, &result)], None, false).unwrap() {
        assert!(r.info().unwrap().resolved);
    }
    assert!(result.destruct().unwrap_err().as_http().is_some());
}

#[test]
fn testWaitWithBody() {
    let result = ResultBase::new(response("OK", 200));
    for result in ResultBase::wait(&[(&result, &result)], None, true).unwrap() {
        let info = result.info().unwrap();
        assert!(info.resolved);
        assert!(info.body_downloaded);
    }
}

#[test]
fn testWaitWithBodyAfterManuallyResolve() {
    let result = ResultBase::new(response("OK", 200));
    result.resolve(None).unwrap();
    let info = result.info().unwrap();
    assert!(info.resolved);
    assert!(!info.body_downloaded);
    for result in ResultBase::wait(&[(&result, &result)], None, true).unwrap() {
        assert!(result.info().unwrap().body_downloaded);
    }
}
