# Known differences between php2rs-async-aws-ses and async-aws/ses 1.17.0

This is the complete list of the known differences between `php2rs-async-aws-ses`
and async-aws/ses 1.17.0. Each one has its reason, and the test that fixes the
behaviour of the port. "Types" in the last column means that the compiler
enforces it.

Review: 2026-12-26. Not yet approved by the owner.

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | Inputs and value objects take arrays with the AWS names, have a setter for each field, and check the arrays when PHP runs. | They are structs with one public field for each AWS field: `SomeInput { queue_url: …, ..SomeInput::default() }`. The required fields of an input are checked when the request is made, with the message of PHP. The required fields of a value object are plain fields. | The compiler does most of the checks. | Types; `unit/input` |
| 2 | A result throws from its destructor, for a failure that nobody read. | See difference 3 of `php2rs-async-aws-core`. | `Drop` in Rust cannot return an error. | `port/dropped_response_test.rs` of the core |
| 3 | The client uses a different signer when the core package is old, with a deprecation notice. | Not ported. | The versions of the crates always fit together. | Types |
| 4 | Getters of `GetSuppressedDestinationResponse` and other results give a non-null value, or PHP throws a `TypeError` when the field is missing. | `get_suppressed_destination()` gives an `Option`, which is `None` when the field is missing. | A missing field is not a programming error of the caller. | `port/missing_field_test.rs` |
