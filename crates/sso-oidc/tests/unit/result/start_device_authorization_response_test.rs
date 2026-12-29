//! Upstream: async-aws/sso-oidc tests/Unit/Result/StartDeviceAuthorizationResponseTest.php

use php2rs_async_aws_sso_oidc::result::StartDeviceAuthorizationResponse;

use crate::support::response;

const JSON: &str = r#"{
            "deviceCode": "yJraWQiOiJrZXktMTU2Njk2ODA4OCIsImFsZyI6IkhTMzIn0EXAMPLEDEVICECODE",
            "expiresIn": 1579729529,
            "interval": 1,
            "userCode": "makdfsk83yJraWQiOiJrZXktMTU2Njk2sImFsZyI6IkhTMzIn0EXAMPLEUSERCODE",
            "verificationUri": "https:\/\/directory-alias-example.awsapps.com\/start\/#\/device",
            "verificationUriComplete": "https:\/\/directory-alias-example.awsapps.com\/start\/#\/device?user_code=makdfsk83yJraWQiOiJrZXktMTU2Njk2sImFsZyI6IkhTMzIn0EXAMPLEUSERCODE"
        }"#;

#[test]
fn testStartDeviceAuthorizationResponse() {
    let result = StartDeviceAuthorizationResponse::new(response(JSON));
    assert_eq!(
        result.get_device_code().unwrap().as_deref(),
        Some("yJraWQiOiJrZXktMTU2Njk2ODA4OCIsImFsZyI6IkhTMzIn0EXAMPLEDEVICECODE")
    );
    assert_eq!(
        result.get_user_code().unwrap().as_deref(),
        Some("makdfsk83yJraWQiOiJrZXktMTU2Njk2sImFsZyI6IkhTMzIn0EXAMPLEUSERCODE")
    );
    assert_eq!(
        result.get_verification_uri().unwrap().as_deref(),
        Some("https://directory-alias-example.awsapps.com/start/#/device")
    );
    assert_eq!(
        result.get_verification_uri_complete().unwrap().as_deref(),
        Some(
            "https://directory-alias-example.awsapps.com/start/#/device?user_code=makdfsk83yJraWQiOiJrZXktMTU2Njk2sImFsZyI6IkhTMzIn0EXAMPLEUSERCODE"
        )
    );
    assert_eq!(result.get_expires_in().unwrap(), Some(1_579_729_529));
    assert_eq!(result.get_interval().unwrap(), Some(1));
}
