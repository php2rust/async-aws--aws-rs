//! The client: its endpoints, its HTTP client and its exceptions.
//!
//! Upstream: none

use php2rs_async_aws_core::Shared;
use php2rs_async_aws_core::aws_client_factory::AwsClientFactory;
use php2rs_async_aws_core::configuration::Configuration;
use php2rs_async_aws_core::credentials::{Credentials, NullProvider};
use php2rs_async_aws_core::exception::Error;
use php2rs_async_aws_core::test::SimpleMockedResponse;
use php2rs_async_aws_kms::KmsClient;
use php2rs_async_aws_kms::exception::{INCORRECT_KEY, INVALID_CIPHERTEXT, NOT_FOUND};
use php2rs_async_aws_kms::input::{DecryptRequest, ListAliasesRequest};
use php2rs_compatibility_tools::value::PhpArray;
use symfony_http_client::mock_http_client::{MockHttpClient, ResponseFactory};

/// Region, endpoint and region of the signature: what
/// `getEndpointMetadata()` of async-aws/kms 1.12.1 gives in PHP.
#[rustfmt::skip]
const ENDPOINTS: &[(&str, &str, &str)] = &[
    ("ProdFips", "https://kms-fips.us-isof-east-1.csp.hci.ic.gov", "us-isof-east-1"),
    ("us-isof-east-1-fips", "https://kms-fips.us-isof-east-1.csp.hci.ic.gov", "us-isof-east-1"),
    ("cn-north-1", "https://kms.cn-north-1.amazonaws.com.cn", "cn-north-1"),
    ("cn-northwest-1", "https://kms.cn-northwest-1.amazonaws.com.cn", "cn-northwest-1"),
    ("eusc-de-east-1", "https://kms.eusc-de-east-1.amazonaws.eu", "eusc-de-east-1"),
    ("af-south-1-fips", "https://kms-fips.af-south-1.amazonaws.com", "af-south-1"),
    ("ap-east-1-fips", "https://kms-fips.ap-east-1.amazonaws.com", "ap-east-1"),
    ("ap-northeast-1-fips", "https://kms-fips.ap-northeast-1.amazonaws.com", "ap-northeast-1"),
    ("ap-northeast-2-fips", "https://kms-fips.ap-northeast-2.amazonaws.com", "ap-northeast-2"),
    ("ap-northeast-3-fips", "https://kms-fips.ap-northeast-3.amazonaws.com", "ap-northeast-3"),
    ("ap-south-1-fips", "https://kms-fips.ap-south-1.amazonaws.com", "ap-south-1"),
    ("ap-south-2-fips", "https://kms-fips.ap-south-2.amazonaws.com", "ap-south-2"),
    ("ap-southeast-1-fips", "https://kms-fips.ap-southeast-1.amazonaws.com", "ap-southeast-1"),
    ("ap-southeast-2-fips", "https://kms-fips.ap-southeast-2.amazonaws.com", "ap-southeast-2"),
    ("ap-southeast-3-fips", "https://kms-fips.ap-southeast-3.amazonaws.com", "ap-southeast-3"),
    ("ap-southeast-4-fips", "https://kms-fips.ap-southeast-4.amazonaws.com", "ap-southeast-4"),
    ("ap-southeast-5-fips", "https://kms-fips.ap-southeast-5.amazonaws.com", "ap-southeast-5"),
    ("ap-southeast-7-fips", "https://kms-fips.ap-southeast-7.amazonaws.com", "ap-southeast-7"),
    ("ca-central-1-fips", "https://kms-fips.ca-central-1.amazonaws.com", "ca-central-1"),
    ("ca-west-1-fips", "https://kms-fips.ca-west-1.amazonaws.com", "ca-west-1"),
    ("eu-central-1-fips", "https://kms-fips.eu-central-1.amazonaws.com", "eu-central-1"),
    ("eu-central-2-fips", "https://kms-fips.eu-central-2.amazonaws.com", "eu-central-2"),
    ("eu-north-1-fips", "https://kms-fips.eu-north-1.amazonaws.com", "eu-north-1"),
    ("eu-south-1-fips", "https://kms-fips.eu-south-1.amazonaws.com", "eu-south-1"),
    ("eu-south-2-fips", "https://kms-fips.eu-south-2.amazonaws.com", "eu-south-2"),
    ("eu-west-1-fips", "https://kms-fips.eu-west-1.amazonaws.com", "eu-west-1"),
    ("eu-west-2-fips", "https://kms-fips.eu-west-2.amazonaws.com", "eu-west-2"),
    ("eu-west-3-fips", "https://kms-fips.eu-west-3.amazonaws.com", "eu-west-3"),
    ("il-central-1-fips", "https://kms-fips.il-central-1.amazonaws.com", "il-central-1"),
    ("me-central-1-fips", "https://kms-fips.me-central-1.amazonaws.com", "me-central-1"),
    ("me-south-1-fips", "https://kms-fips.me-south-1.amazonaws.com", "me-south-1"),
    ("mx-central-1-fips", "https://kms-fips.mx-central-1.amazonaws.com", "mx-central-1"),
    ("sa-east-1-fips", "https://kms-fips.sa-east-1.amazonaws.com", "sa-east-1"),
    ("us-east-1-fips", "https://kms-fips.us-east-1.amazonaws.com", "us-east-1"),
    ("us-east-2-fips", "https://kms-fips.us-east-2.amazonaws.com", "us-east-2"),
    ("us-west-1-fips", "https://kms-fips.us-west-1.amazonaws.com", "us-west-1"),
    ("us-west-2-fips", "https://kms-fips.us-west-2.amazonaws.com", "us-west-2"),
    ("us-gov-east-1-fips", "https://kms-fips.us-gov-east-1.amazonaws.com", "us-gov-east-1"),
    ("us-gov-west-1-fips", "https://kms-fips.us-gov-west-1.amazonaws.com", "us-gov-west-1"),
    ("eu-isoe-west-1", "https://kms.eu-isoe-west-1.cloud.adc-e.uk", "eu-isoe-west-1"),
    ("us-iso-east-1", "https://kms.us-iso-east-1.c2s.ic.gov", "us-iso-east-1"),
    ("us-iso-west-1", "https://kms.us-iso-west-1.c2s.ic.gov", "us-iso-west-1"),
    ("us-isob-east-1", "https://kms.us-isob-east-1.sc2s.sgov.gov", "us-isob-east-1"),
    ("us-isob-west-1", "https://kms.us-isob-west-1.sc2s.sgov.gov", "us-isob-west-1"),
    ("us-isof-east-1", "https://kms.us-isof-east-1.csp.hci.ic.gov", "us-isof-east-1"),
    ("us-isof-south-1", "https://kms.us-isof-south-1.csp.hci.ic.gov", "us-isof-south-1"),
    ("eu-isoe-west-1-fips", "https://kms-fips.eu-isoe-west-1.cloud.adc-e.uk", "eu-isoe-west-1"),
    ("us-iso-east-1-fips", "https://kms-fips.us-iso-east-1.c2s.ic.gov", "us-iso-east-1"),
    ("us-iso-west-1-fips", "https://kms-fips.us-iso-west-1.c2s.ic.gov", "us-iso-west-1"),
    ("us-isob-east-1-fips", "https://kms-fips.us-isob-east-1.sc2s.sgov.gov", "us-isob-east-1"),
    ("us-isof-south-1-fips", "https://kms-fips.us-isof-south-1.csp.hci.ic.gov", "us-isof-south-1"),
    ("eu-west-1", "https://kms.eu-west-1.amazonaws.com", "eu-west-1"),
    ("us-east-1", "https://kms.us-east-1.amazonaws.com", "us-east-1"),
];

#[test]
fn each_region_has_the_endpoint_of_php() {
    let client = KmsClient::new(
        Configuration::create(&PhpArray::new()).unwrap(),
        Some(Box::new(Credentials::new("key", "secret", None, None))),
        None,
        None,
    )
    .unwrap();
    for (region, endpoint, sign_region) in ENDPOINTS {
        let input = ListAliasesRequest {
            region: Some((*region).to_owned()),
            ..ListAliasesRequest::default()
        };
        let url = client.api().presign(&input, None).unwrap();
        assert!(url.starts_with(&format!("{endpoint}/?")), "{region}: {url}");
        assert!(
            url.contains(&format!("%2F{sign_region}%2Fkms%2Faws4_request")),
            "{region}: {url}"
        );
    }
}

/// A client on a given HTTP client, which answers with an error.
fn failing(code: &str) -> KmsClient {
    let content = format!(r#"{{"__type": "{code}", "message": "Not possible"}}"#);
    let mocked = SimpleMockedResponse::new(&content, &[], 400);
    let http_client = MockHttpClient::new(ResponseFactory::response(mocked.mock()), None);
    KmsClient::new(
        Configuration::create(&PhpArray::new()).unwrap(),
        Some(Box::new(NullProvider)),
        Some(Shared::new(http_client)),
        None,
    )
    .unwrap()
}

#[test]
fn an_error_code_gives_its_exception() {
    for (code, class, name) in [
        ("NotFoundException", NOT_FOUND, "NotFoundException"),
        (
            "InvalidCiphertextException",
            INVALID_CIPHERTEXT,
            "InvalidCiphertextException",
        ),
        (
            "IncorrectKeyException",
            INCORRECT_KEY,
            "IncorrectKeyException",
        ),
    ] {
        let result = failing(code).decrypt(&DecryptRequest::default()).unwrap();
        let error: Error = result.get_plaintext().unwrap_err();
        assert_eq!(error.class(), class.class);
        assert_eq!(error.class(), format!("AsyncAws\\Kms\\Exception\\{name}"));
        assert_eq!(error.as_http().unwrap().get_aws_code(), Some(code));
        assert_eq!(
            error.as_http().unwrap().get_aws_message(),
            Some("Not possible")
        );
    }
}

#[test]
fn the_factory_makes_the_client() {
    let factory = AwsClientFactory::new(
        Configuration::create(&PhpArray::new()).unwrap(),
        None,
        None,
        None,
    );
    assert!(factory.unwrap().get::<KmsClient>().is_ok());
}
