//! Upstream: async-aws/sns tests/Unit/Input/CreatePlatformEndpointInputTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_sns::input::CreatePlatformEndpointInput;

#[test]
fn testRequest() {
    let input = CreatePlatformEndpointInput { platform_application_arn: Some("arn:aws:sns:us-west-2:123456789012:app/GCM/gcmpushapp".to_owned()), token: Some("APA91bGi7fFachkC1xjlqT66VYEucGHochmf1VQAr9k...jsM0PKPxKhddCzx6paEsyay9Zn3D4wNUJb8m6HZrBEXAMPLE".to_owned()), custom_user_data: Some("UserId=27576823".to_owned()), attributes: Some(vec![("change me".to_owned(), "change me".to_owned())]), ..CreatePlatformEndpointInput::default() };
    let expected = r"
    POST / HTTP/1.0
    Content-Type: application/x-www-form-urlencoded

    Action=CreatePlatformEndpoint
    &Version=2010-03-31
    &Attributes.entry.1.key=change+me
    &Attributes.entry.1.value=change+me
    &CustomUserData=UserId%3D27576823
    &PlatformApplicationArn=arn%3Aaws%3Asns%3Aus-west-2%3A123456789012%3Aapp%2FGCM%2Fgcmpushapp
    &Token=APA91bGi7fFachkC1xjlqT66VYEucGHochmf1VQAr9k...jsM0PKPxKhddCzx6paEsyay9Zn3D4wNUJb8m6HZrBEXAMPLE
        ";

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
