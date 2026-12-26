# Known differences between php2rs-async-aws-core and async-aws/core 1.30.0

This is the complete list of the known differences between `php2rs-async-aws-core`
and async-aws/core 1.30.0. Each one has its reason, and the test that fixes the
behaviour of the port. "Types" in the last column means that the compiler
enforces it.

Review: 2026-12-26. Not yet approved by the owner.

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | The factory has one method for each AWS package, such as `sqs()`. A method throws `MissingDependency` when its package is not installed. | `AwsClientFactory::get::<SqsClient>()` works for each crate that implements `ServiceClient`. A crate that is not there does not compile. Only `sts()` has its own method. | The core crate cannot depend on the crates that depend on it. | `port/aws_client_factory_test.rs` |
| 2 | Single sign-on (SSO) profiles work when `async-aws/sso` and `async-aws/sso-oidc` are installed. | SSO profiles give no credentials, with the log message that PHP writes when the packages are missing. | These two packages have no port (issue 8). | `port/sso_profile_test.rs` |
| 3 | A response that nobody read throws its error when PHP destroys it. | The error goes to the log only. `Response::destruct()` and `ResultBase::destruct()` give the error to a caller that wants it. | `Drop` in Rust cannot return an error. | `port/dropped_response_test.rs` |
| 4 | Two uses give a deprecation notice: an endpoint with `%region%` or `%service%`, and a client that does not override `getEndpointMetadata()`. | An endpoint with these texts works, without the notice. A client must define its endpoint metadata. | The port has no notices. The compiler finds the second one. | Types; `unit/abstract_api_test.rs` |
| 5 | Clients extend `AbstractApi`, and can override each of its methods. | A client has an `AbstractApi` and an `ApiDefinition` with the methods that upstream clients override: metadata, error factory, signers and discovery. | Rust has no class inheritance. | Types |
| 6 | Exceptions are classes. | `Error` has one variant for each class. `class()` and `is_a()` give the PHP names. The HTTP exceptions of a service are constants of `HttpExceptionClass`. | A caller can match all errors. | `unit/exception` |
| 7 | Configuration, inputs and value objects take arrays, and throw for a wrong key or type. | They are structs. `Configuration::create()` still takes an array and checks the names of the options. | The compiler does the check. | Types; `unit/configuration_test.rs` |
| 8 | A resource body is a PHP resource. A result stream gives a `php://temp` resource, which moves to a file when it is large. | `Resource` holds any reader that can seek, such as a file. The content of a result stream and of `RewindableStream` stays in memory. | Rust has no PHP resources. | `port/response_stream_test.rs`, `unit/stream` |
| 9 | A chunk size of 0 or less, or a callable that does not return a string, is an error while PHP reads. | A chunk size of 0 is 1. A callable returns bytes or an error. | The compiler does the check. | Types |
| 10 | `hash()` of a stream takes each algorithm of PHP. | It takes `sha256`, and gives PHP's error for another name. | AsyncAws uses no other algorithm. | `unit/signer/signer_v4_test.rs` |
| 11 | `PsrCacheProvider` and `SymfonyCacheProvider` keep a PHP object, under a key from `serialize()` of the configuration. | They keep an array, under a key of their own. PHP and Rust programs that share a cache do not share these credentials. | The PHP objects do not exist in Rust. | `port/credential_caches_test.rs` |
| 12 | The log context `exception` is an object. | It is an object for the credential providers, and the text of the error for the two shared caches. | A cache can give any Rust error, which has no PHP class. | `port/credential_caches_test.rs` |
| 13 | The debug log has the body object of a request that is not a string. | It has the callback that the HTTP client reads. | The callback is what the HTTP client gets. | `port/streamed_body_test.rs` |
| 14 | `SimpleMockedResponse::cancel()` throws `Not implemented`. | It does nothing. | `cancel()` of the HTTP contract returns no error. | Types |
| 15 | The test helpers use PHPUnit. `ResultMockFactory` finds the properties of a result with reflection, and refuses a wrong class or property. | The helpers are functions that panic. A mocked result takes the data struct of the result. | The compiler does the check. | `unit/test/result_mock_factory_test.rs` |
| 16 | `ResultMockFactory::createFailing()`, `waiter()` and the other methods build the objects with reflection. | They use constructors that the crate has for this purpose. | Rust has no reflection. | `unit/test/result_mock_factory_test.rs` |
