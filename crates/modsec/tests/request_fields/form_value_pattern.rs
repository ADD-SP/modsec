#[path = "../../../../verification/form-value-pattern/client.rs"]
mod client;

#[test]
fn ordinary_form_value_pattern_capture_and_concrete_name() {
    for (source, expected) in [
        (
            include_str!("../../../../verification/form-value-pattern/capture.conf"),
            include_str!("../../../../verification/form-value-pattern/before/capture.native"),
        ),
        (
            include_str!("../../../../verification/form-value-pattern/name.conf"),
            include_str!("../../../../verification/form-value-pattern/before/name.native"),
        ),
        (
            include_str!("../../../../verification/form-value-pattern/literal.conf"),
            include_str!("../../../../verification/form-value-pattern/before/literal.native"),
        ),
        (
            include_str!("../../../../verification/form-value-pattern/adjacent.conf"),
            include_str!("../../../../verification/form-value-pattern/before/adjacent.native"),
        ),
        (
            include_str!("../../../../verification/form-value-pattern/combined.conf"),
            include_str!("../../../../verification/form-value-pattern/before/combined.native"),
        ),
        (
            include_str!("../../../../verification/form-value-pattern/combined-control.conf"),
            include_str!(
                "../../../../verification/form-value-pattern/before/combined-control.native"
            ),
        ),
    ] {
        assert_eq!(client::observe(source).unwrap(), expected, "{source}");
    }
}
