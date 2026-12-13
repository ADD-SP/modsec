use std::{
    fs,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

fn invoke(left: &str, right: &str) -> i32 {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("compare-a-{nonce}"));
    fs::create_dir(&dir).unwrap();
    let a = dir.join("a.tsv");
    let b = dir.join("b.tsv");
    let out = dir.join("out.txt");
    fs::write(&a, left).unwrap();
    fs::write(&b, right).unwrap();
    let binary = std::env::var("CARGO_BIN_EXE_compare-a").unwrap();
    let status = Command::new(binary)
        .args([a.as_os_str(), b.as_os_str(), out.as_os_str()])
        .status()
        .unwrap();
    fs::remove_dir_all(dir).unwrap();
    status.code().unwrap_or(255)
}

#[test]
fn unavailable_observations_never_exit_successfully() {
    let complete = "case\tx\tcomplete\n";
    for (a, b) in [
        ("case\tx\tincomplete\n", "case\tx\tincomplete\n"),
        ("case\tx\tfault\tcrash\n", "case\tx\tfault\tcrash\n"),
        ("case\tx\tincomplete\n", complete),
        (complete, "case\tx\tfault\tcrash\n"),
    ] {
        assert_eq!(invoke(a, b), 3, "{a:?} versus {b:?}");
    }
}

#[test]
fn complete_equal_and_difference_have_distinct_statuses() {
    let a = "case\tx\tcomplete\ntoken\tx\tword\t61\t0\t1\t1\t1\n";
    let b = "case\tx\tcomplete\ntoken\tx\tword\t62\t0\t1\t1\t1\n";
    assert_eq!(invoke(a, a), 0);
    assert_eq!(invoke(a, b), 1);
}

#[test]
fn incomplete_takes_precedence_over_differences_in_either_case_order() {
    let ref_diff = "case\ta_diff\tcomplete\ntoken\ta_diff\tword\t61\t0\t1\t1\t1\n";
    let cand_diff = "case\ta_diff\tcomplete\ntoken\ta_diff\tword\t62\t0\t1\t1\t1\n";
    let incomplete = "case\tz_incomplete\tincomplete\n";
    let variants = [
        (
            format!("{ref_diff}{incomplete}"),
            format!("{cand_diff}{incomplete}"),
        ),
        (
            format!("{incomplete}{ref_diff}"),
            format!("{incomplete}{cand_diff}"),
        ),
        (
            format!("{ref_diff}{incomplete}"),
            format!("{incomplete}{cand_diff}"),
        ),
    ];
    for (reference, candidate) in variants {
        assert_eq!(invoke(&reference, &candidate), 3);
    }
}

#[test]
fn rejects_empty_batches_and_keeps_nonempty_positive_control() {
    let complete = "case\tx\tcomplete\ntoken\tx\tword\t61\t0\t1\t1\t1\n";
    for empty in ["", "\n", " \t\n"] {
        assert_eq!(invoke(empty, empty), 2, "empty batch {empty:?}");
    }
    assert_eq!(invoke(complete, complete), 0);
}

#[test]
fn rejects_zero_line_or_column_coordinates_instead_of_accepting_equality() {
    let valid = "case\tx\tcomplete\ntoken\tx\tword\t61\t0\t1\t1\t1\n";
    for malformed in [
        "case\tx\tcomplete\ntoken\tx\tword\t61\t0\t1\t0\t1\n",
        "case\tx\tcomplete\ntoken\tx\tword\t61\t0\t1\t1\t0\n",
        "case\tx\tcomplete\ntoken\tx\tword\t61\t0\t1\t0\t0\n",
    ] {
        assert_eq!(invoke(malformed, valid), 2, "malformed: {malformed:?}");
        assert_eq!(invoke(valid, malformed), 2, "malformed: {malformed:?}");
    }
    assert_eq!(invoke(valid, valid), 0);
}
