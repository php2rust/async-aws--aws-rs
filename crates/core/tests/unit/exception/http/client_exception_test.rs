//! Upstream: async-aws/core tests/Unit/Exception/Http/ClientExceptionTest.php

use php2rs_async_aws_core::aws_error::AwsError;
use php2rs_async_aws_core::exception::{HttpException, HttpExceptionClass, HttpKind};
use php2rs_async_aws_core::test::SimpleMockedResponse;

#[test]
fn testException() {
    let response =
        SimpleMockedResponse::new("content", &[("content-type", &["application/json"])], 400);
    let aws_error = AwsError::new(
        Some("code".to_owned()),
        Some("message".to_owned()),
        Some("type".to_owned()),
        Some("detail".to_owned()),
    );
    let exception = HttpException::new(
        HttpExceptionClass::core(HttpKind::Client),
        response,
        Some(aws_error),
    );
    assert_eq!(400, exception.get_code());
    assert_eq!(Some("message"), exception.get_aws_message());
    assert_eq!(Some("code"), exception.get_aws_code());
    assert_eq!(Some("type"), exception.get_aws_type());
    assert_eq!(Some("detail"), exception.get_aws_detail());
    assert!(
        exception
            .get_message()
            .contains("HTTP 400 returned for \"\".")
    );
    assert!(exception.get_message().contains("Message: message"));
}
