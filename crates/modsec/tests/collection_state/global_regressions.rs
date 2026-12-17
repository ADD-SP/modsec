#[path = "../global_regressions/global_dynamic_bucket.rs"]
mod global_dynamic_bucket;
#[path = "../global_regressions/global_keyed_reader.rs"]
mod global_keyed_reader;
#[path = "../global_regressions/global_presence_count.rs"]
mod global_presence_count;
#[path = "../global_regressions/global_unconditional_count.rs"]
mod global_unconditional_count;

#[test]
fn host_global_expiry_boundaries_are_deterministic_and_isolated() {
    use modsec::collections::GlobalCollection;
    use std::time::{Duration, UNIX_EPOCH};

    let globals = GlobalCollection::new();
    let binding = globals.bind();
    let start = UNIX_EPOCH + Duration::from_secs(100);
    binding.create_for("fruit-a", "label", b"pear").unwrap();
    binding
        .set_expiry_at("fruit-a", "label", start + Duration::from_secs(5))
        .unwrap();
    assert_eq!(
        binding
            .get_at("fruit-a", "label", start + Duration::from_secs(4))
            .unwrap(),
        Some(b"pear".to_vec())
    );
    assert_eq!(
        binding
            .get_at("fruit-a", "label", start + Duration::from_secs(5))
            .unwrap(),
        None
    );

    binding.create_for("fruit-a", "zero", b"plum").unwrap();
    binding
        .set_expiry_after("fruit-a", "zero", start, Duration::ZERO)
        .unwrap();
    assert_eq!(binding.get_at("fruit-a", "zero", start).unwrap(), None);
    binding.create_for("fruit-a", "plain", b"apple").unwrap();
    assert_eq!(
        binding
            .get_at("fruit-a", "plain", start + Duration::from_secs(50))
            .unwrap(),
        Some(b"apple".to_vec())
    );
    assert_eq!(binding.get_for("fruit-b", "plain").unwrap(), None);
}
