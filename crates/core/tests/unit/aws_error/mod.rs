//! Tests of tests/Unit/AwsError.
//!
//! Upstream: none

mod chain_aws_error_factory_test;
mod json_rest_aws_error_factory_test;
mod json_rpc_aws_error_factory_test;
mod xml_aws_error_factory_test;

use php2rs_compatibility_tools::value::{PhpArray, Value};

use crate::support::assoc;

/// `['x-amzn-errortype' => ['foo']]`.
fn error_type_foo() -> PhpArray {
    assoc([(
        "x-amzn-errortype",
        Value::Array(PhpArray::list([Value::from("foo")])),
    )])
}
