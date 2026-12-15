use enrollment_readback::{EMPTY_KAT, FRUIT_KAT, summarize};

fn main() {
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
