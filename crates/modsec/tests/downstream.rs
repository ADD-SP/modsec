// This integration test is compiled as a separate crate, like a downstream
// consumer, rather than as part of the library itself.
use modsec as _;

#[test]
fn library_is_available_to_an_external_consumer() {
    // Importing the crate above requires Cargo and rustc to resolve the library
    // as an external dependency; running this test verifies the consumer binary
    // can be linked and executed without relying on internal crate modules.
    assert_eq!(env!("CARGO_PKG_NAME"), "modsec");
}
