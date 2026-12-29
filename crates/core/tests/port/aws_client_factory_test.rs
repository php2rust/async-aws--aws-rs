//! `AwsClientFactory`.
//!
//! Upstream: none

use php2rs_async_aws_core::Shared;
use php2rs_async_aws_core::aws_client_factory::AwsClientFactory;
use php2rs_async_aws_core::configuration::Configuration;
use php2rs_async_aws_core::credentials::Credentials;
use php2rs_async_aws_core::sts::GetCallerIdentityRequest;
use php2rs_async_aws_sqs::SqsClient;
use symfony_http_client::mock_http_client::{MockHttpClient, ResponseFactory};

use crate::support::{assoc, s};

#[test]
fn a_factory_gives_one_client_per_service_with_its_configuration() {
    let configuration = assoc([("region", s("eu-west-3"))]);
    let http_client = Shared::new(MockHttpClient::new(ResponseFactory::None, None));
    let factory = AwsClientFactory::new(
        Configuration::create(&configuration).unwrap(),
        Some(Box::new(Credentials::new("key", "secret", None, None))),
        Some(http_client.clone()),
        None,
    )
    .unwrap();

    let sqs = factory.get::<SqsClient>().unwrap();
    assert!(Shared::ptr_eq(&sqs, &factory.get::<SqsClient>().unwrap()));

    let sts = factory.sts().unwrap();
    let url = sts
        .api()
        .presign(&GetCallerIdentityRequest::default(), None);
    let url = url.unwrap();
    assert!(url.starts_with("https://sts.eu-west-3.amazonaws.com/?"));
    assert!(url.contains("X-Amz-Credential=key%2F"));
    sts.get_caller_identity(&GetCallerIdentityRequest::default())
        .unwrap()
        .base()
        .resolve(None)
        .unwrap();
    assert_eq!(http_client.get_requests_count(), 1);

    let sso = factory.sso().unwrap();
    assert!(Shared::ptr_eq(&sso, &factory.sso().unwrap()));
    let sso_oidc = factory.sso_oidc().unwrap();
    assert!(Shared::ptr_eq(&sso_oidc, &factory.sso_oidc().unwrap()));
}
