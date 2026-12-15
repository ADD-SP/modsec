use modsec::{Engine, EnrolledRuleKind, RuleSet};

/// Aggregate view of compiler-retained top-level enrollment metadata.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct EnrollmentSummary {
    pub by_phase: [usize; 6],
    pub chains: usize,
    pub missing_ids: usize,
}

/// Load synthetic configuration through the public engine API and summarize retained groups.
pub fn summarize(source: &str) -> Result<(RuleSet, EnrollmentSummary), modsec::LoadError> {
    let rules = Engine.load(source)?;
    let mut summary = EnrollmentSummary::default();
    for entry in rules.enrolled_rules() {
        if let Some(count) = summary.by_phase.get_mut(entry.phase as usize) {
            *count += 1;
        }
        summary.chains += usize::from(entry.kind == EnrolledRuleKind::SecRule && entry.chained);
        summary.missing_ids += usize::from(entry.declared_id.is_none());
    }
    Ok((rules, summary))
}

fn main() {
    const EMPTY: &str = "";
    match summarize(EMPTY) {
        Ok((rules, summary)) => println!(
            "groups_by_phase={:?} chains={} missing_ids={} mode={:?} arguments_limit={} separator={} request_body_access={:?} response_body_access={} response_body_limit={}",
            &summary.by_phase[1..], summary.chains, summary.missing_ids,
            rules.rule_engine_mode_setting(), rules.arguments_limit(), rules.argument_separator(),
            rules.request_body_policy().access, rules.response_body_access(), rules.response_body_limit()
        ),
        Err(error) => { eprintln!("configuration load failed: {error}"); std::process::exit(2); }
    }
}
