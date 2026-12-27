# Known differences between php2rs-async-aws-kms and async-aws/kms 1.12.1

This is the complete list of the known differences between `php2rs-async-aws-kms`
and async-aws/kms 1.12.1. Each one has its reason, and the test that fixes the
behaviour of the port. "Types" in the column "Test" means that the compiler
enforces it.

Review: 2026-12-27. Not yet approved by the owner. Differences 1 to 3 are the
same as in the other service crates, where the owner approved them on 2026-12-26.
Each difference has an issue in this repository.

| No. | In PHP | In this port | Reason | Test | Issue |
|---|---|---|---|---|---|
| 1 | Inputs and value objects take arrays with the AWS names, have a setter for each field, and check the arrays when PHP runs. | They are structs with one public field for each AWS field: `SomeInput { key_id: …, ..SomeInput::default() }`. The required fields of an input are checked when the request is made, with the message of PHP. The required fields of a value object are plain fields. | The compiler does most of the checks. | Types; `unit/input` | [#25](https://github.com/php2rust/async-aws--aws-rs/issues/25) |
| 2 | A result throws from its destructor, for a failure that nobody read. | See difference 3 of `php2rs-async-aws-core`. | `Drop` in Rust cannot return an error. | `port/dropped_response_test.rs` of the core | [#11](https://github.com/php2rust/async-aws--aws-rs/issues/11) |
| 3 | A result with pages is an iterator of its items. Its getters take `$currentPageOnly`. | `get_iterator()` and the getters, which take `current_page_only`, give an `Items` iterator of `Result`s. An error of a later page is an item, after which the iterator ends. | A Rust iterator cannot throw. | `port/pagination_test.rs` of `php2rs-async-aws-kms` | [#27](https://github.com/php2rust/async-aws--aws-rs/issues/27) |
| 4 | `CustomerMasterKeySpec` is deprecated: `CreateKeyRequest`, `KeyMetadata` and `GetPublicKeyResponse` give a silenced deprecation notice when a program uses it. | No notice. | PHP shows the notice only to an error handler. | None: there is nothing to see | [#32](https://github.com/php2rust/async-aws--aws-rs/issues/32) |
