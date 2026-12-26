//! Upstream: async-aws/core tests/Unit/Credentials/DateFromResultTest.php

use php2rs_async_aws_core::credentials::date_from_result;
use php2rs_async_aws_core::result::ResultBase;
use php2rs_async_aws_core::test::SimpleMockedResponse;

use crate::support::responses;

#[test]
fn testWithValidDate() {
    let time = "2020-10-29 17:42:00";
    let response = responses(&[SimpleMockedResponse::new("", &[("date", &[time])], 200)])
        .pop()
        .unwrap();
    let result = ResultBase::new(response);
    let output = date_from_result(&result).unwrap().unwrap();
    assert_eq!(time, output.format("Y-m-d H:i:s"));
}

#[test]
fn testWithNoDate() {
    let response = responses(&[SimpleMockedResponse::new("", &[], 200)])
        .pop()
        .unwrap();
    let result = ResultBase::new(response);
    assert!(date_from_result(&result).unwrap().is_none());
}
