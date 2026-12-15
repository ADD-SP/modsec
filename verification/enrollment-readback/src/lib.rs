use modsec::{Engine, EnrolledRuleKind, RuleSet};

/// Deterministic synthetic compatibility inputs shared with the native counterpart.
pub const EMPTY_KAT: &str = "";
pub const FRUIT_KAT: &str = concat!(
    "SecRuleEngine On\n",
    "SecArgumentsLimit 77\n",
    "SecArgumentSeparator ;\n",
    "SecRequestBodyAccess Off\n",
    "SecResponseBodyAccess On\n",
    "SecMarker FRUIT_START\n",
    "SecAction \"id:711001,phase:1,pass\"\n",
    "SecRule REQUEST_METHOD \"@streq GET\" \"id:711002,phase:2,chain,pass\"\n",
    "SecRule REQUEST_URI \"@contains /fruit\" \"\"\n",
    "SecRule REQUEST_URI \"@contains /pear\" \"id:711003,phase:2,pass\"\n",
);

/// Aggregate retained top-level groups; phase index zero is unused.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct EnrollmentSummary {
    pub by_phase: [usize; 6],
    pub chains: usize,
    pub missing_ids: usize,
}

/// Load configuration with the public engine API and retain aggregate compiler metadata.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_kat_loads_with_defaults_and_no_enrollments() {
        let (rules, summary) = summarize(EMPTY_KAT).unwrap();
        assert_eq!(summary, EnrollmentSummary::default());
        assert_eq!(rules.arguments_limit(), 1000);
        assert_eq!(rules.argument_separator(), b'&');
        assert!(!rules.response_body_access());
    }

    #[test]
    fn fruit_kat_reports_retained_groups_and_effective_settings() {
        let (rules, summary) = summarize(FRUIT_KAT).unwrap();
        assert_eq!(summary.by_phase[1], 1);
        assert_eq!(summary.by_phase[2], 2);
        assert_eq!(summary.chains, 1);
        assert_eq!(summary.missing_ids, 0);
        assert_eq!(rules.arguments_limit(), 77);
        assert_eq!(rules.argument_separator(), b';');
        assert!(rules.response_body_access());
        assert_eq!(rules.request_body_policy().access, modsec::BodyAccess::Off);
    }

    #[test]
    fn malformed_input_returns_a_load_error() {
        assert!(summarize("SecDefinitelyNotARealDirective value").is_err());
    }
}
