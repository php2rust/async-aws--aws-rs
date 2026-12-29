# What `php2rs-async-aws-core` ports

The source is async-aws/core 1.30.0, at the commit in `parity/packages.tsv` of the
repository.

- Source files: 91 of 91 ported.
- Upstream tests: 81 ported, 3 `n/a`, 0 pending.

The `n/a` tests are two for `ResultMockFactory`, whose errors the compiler finds, and one that needs the S3 client, which has no port.

The lists are `parity/classes/async-aws/core.tsv` (files) and
`parity/async-aws/core.tsv` (tests) in the repository. The paths in this table
are below `crates/core/tests/`.

| Contract | Source | Evidence |
|---|---|---|
| Configuration, environment and shared files | `Configuration`, `EnvVar`, `IniFileLoader` | `unit/configuration_test.rs`, `unit/credentials` |
| Signature Version 4 | `Signer/` | `unit/signer/signer_v4_test.rs` |
| Requests, responses, errors, retries | `AbstractApi`, `Response`, `AwsError/`, `HttpClient/` | `unit/abstract_api_test.rs`, `unit/aws_error`, `http_client` |
| Results, waiters, mocks | `Result`, `Waiter`, `Test/` | `unit/result_test.rs`, `integration/waiter_test.rs`, `unit/test` |
| Streams | `Stream/` | `unit/stream`, `port/response_stream_test.rs`, `port/streamed_body_test.rs` |
| Endpoint discovery | `EndpointDiscovery/` | `unit/endpoint_discovery`, `port/endpoint_discovery_test.rs` |
| Credential caches, client factory | `Credentials/*CacheProvider`, `AwsClientFactory` | `port/credential_caches_test.rs`, `port/aws_client_factory_test.rs` |
| Single sign-on (SSO) profiles | `SsoCacheFileLoader`, `SsoTokenProvider`, `IniFileProvider` | `port/sso_profile_test.rs`, recorded from PHP |
| STS client | `Sts/` | `unit/sts_client_test.rs`, `integration/sts_client_test.rs` |

The tests in `integration` that use a server run when
`ASYNC_AWS_TEST_ENDPOINT` names one. Without it they do nothing.
