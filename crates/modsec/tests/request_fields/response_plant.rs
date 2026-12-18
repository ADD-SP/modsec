#[path = "../../../../verification/response-plant/rust_client.rs"]
mod client;

#[test]
fn numeric_name_counts_and_case_association_match_native_across_attachment_phases() {
    let actual = client::replay(
        include_str!("../../../../verification/response-plant/rules.conf"),
        include_str!("../../../../verification/response-plant/inputs.tsv"),
    );
    assert_eq!(
        actual,
        include_str!("../../../../verification/response-plant/actual/actual.native")
    );
}
