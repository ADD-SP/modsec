//! Ordinary character references, exercised without rule/filter predicates.
use modsec::{Transformation, apply_transformations};

#[test]
fn ordinary_fruit_character_reference_bytes() {
    let cases = include_bytes!("../../../../verification/gaps/T-2489/cases.tsv");
    let mut count = 0;
    let mut changed = 0;
    let mut failures = Vec::new();
    for line in cases.split(|byte| *byte == b'\n').filter(|l| !l.is_empty()) {
        let fields: Vec<_> = line.split(|byte| *byte == b'\t').collect();
        assert_eq!(fields.len(), 3);
        let id = std::str::from_utf8(fields[0]).unwrap();
        let output = apply_transformations(fields[1], &[Transformation::HtmlEntityDecode]);
        count += 1;
        changed += usize::from(output.as_ref() != fields[1]);
        let hex: String = output.iter().map(|b| format!("{b:02x}")).collect();
        println!(
            "{id}\tchanged={}\twidth={}\thex={hex}",
            output.as_ref() != fields[1],
            output.len()
        );
        if output.as_ref() != fields[2] {
            failures.push(id);
        }
    }
    println!(
        "cases={count} changed={changed} mismatches={}",
        failures.len()
    );
    assert_eq!(count, 25);
    assert!(failures.is_empty(), "mismatches: {failures:?}");
}
