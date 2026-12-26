//! What happens with an error that nobody read.
//!
//! Upstream: none

use crate::support::response;

#[test]
fn destruct_gives_an_error_that_nobody_read() {
    assert_eq!(response("no", 500).destruct().unwrap_err().get_code(), 500);
    response("yes", 200).destruct().unwrap();
}

#[test]
fn destruct_does_not_give_an_error_twice() {
    let response = response("no", 500);
    response.resolve(None).unwrap_err();
    response.destruct().unwrap();
}
