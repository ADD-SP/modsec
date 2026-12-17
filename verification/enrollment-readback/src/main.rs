use enrollment_readback::{EMPTY_KAT, FRUIT_KAT, summarize};

fn main() {
    if std::env::args().nth(1).as_deref() == Some("fixed-crs-source-receipts-only") {
        if std::env::args().len() != 2 {
            eprintln!("receipts=unavailable reason=unexpected_arguments");
            std::process::exit(2);
        }
        match enrollment_readback::fixed_receipts::load_fixed_crs_source_receipts() {
            Ok(report) => println!("{report}"),
            Err(reason) => {
                eprintln!("receipts=unavailable reason={reason}");
                std::process::exit(2);
            }
        }
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("fixed-crs-load-only") {
        match enrollment_readback::load_fixed_crs() {
            Ok((_rules, summary)) => println!(
                "load=success load_instance=rust-pid-{} receipts=29 groups={} groups_by_phase={:?} invalid_phase={} id_buckets={} id_multiset_sha256={} missing_ids={} chain_starters={} retained_members_v1={} extent_histogram_v1={:?} standalone_groups_v1={} engine_on={:?} request_body_access={:?} request_body_limit={:?} request_body_no_files_limit={:?} response_body_access={:?}",
                std::process::id(),
                summary.groups,
                summary.by_phase,
                summary.invalid_phase,
                summary.by_phase_id.len(),
                summary.multiset_sha256.as_deref().unwrap_or("unavailable"),
                summary.missing_ids,
                summary.chain_starters,
                summary.retained_members_v1,
                summary.extent_histogram_v1,
                summary.standalone_groups_v1,
                summary.engine_on,
                summary.request_body_access,
                summary.request_body_limit,
                summary.request_body_no_files_limit,
                summary.response_body_access
            ),
            Err(_) => {
                eprintln!("load=unavailable");
                std::process::exit(2);
            }
        }
        return;
    }
    for (label, source) in [("empty", EMPTY_KAT), ("fruit", FRUIT_KAT)] {
        match summarize(source) {
            Ok((rules, summary)) => println!(
                "{label}: groups_by_phase={:?} chains={} missing_ids={} mode={:?} arguments_limit={} separator={} request_body_access={:?} response_body_access={} response_body_limit={}",
                &summary.by_phase[1..],
                summary.chains,
                summary.missing_ids,
                rules.rule_engine_mode_setting(),
                rules.arguments_limit(),
                rules.argument_separator() as char,
                rules.request_body_policy().access,
                rules.response_body_access(),
                rules.response_body_limit()
            ),
            Err(error) => {
                eprintln!("configuration load failed: {error}");
                std::process::exit(2);
            }
        }
    }
}
