//! Optional checks against the pinned OWASP CRS checkout in §A.

use modsec::defaults;

/// Verify each original SecDefaultAction directive in the pinned setup file.
///
/// Run with `cargo test -p modsec --test default_action_crs -- --ignored`.
#[test]
#[ignore = "requires the pinned §A CRS checkout"]
fn lowers_unmodified_crs_default_action_lines() {
    let setup = std::fs::read_to_string("/opt/owasp-crs-4.31.0/crs-setup.conf.example")
        .expect("pinned CRS setup file");
    let mut found = 0;
    for line in setup
        .lines()
        .filter(|line| line.starts_with("SecDefaultAction "))
    {
        let body = line.strip_prefix("SecDefaultAction ").unwrap();
        let lowered = defaults::lower(body)
            .unwrap_or_else(|error| panic!("failed to lower unchanged CRS line `{line}`: {error}"));
        assert_eq!(lowered.phase as u8, (found + 1) as u8);
        found += 1;
    }
    assert_eq!(found, 5, "expected all five CRS defaults");
}
