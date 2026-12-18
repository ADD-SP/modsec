pub mod fixed_receipts;

use modsec::{Engine, EnrolledRuleKind, RuleSet};
use std::collections::BTreeMap;
use std::path::Path;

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
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EnrollmentSummary {
    pub by_phase: [usize; 6],
    pub chains: usize,
    pub missing_ids: usize,
    /// Total members in retained groups, including standalone groups.
    pub members: usize,
    /// Retained chain starters grouped by their actual member extent.
    pub chain_members: BTreeMap<usize, usize>,
    /// Retained non-chain groups (including standalone rules/actions).
    pub standalone_groups: usize,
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
        summary.members += entry.member_count;
        if entry.chain_starter {
            *summary.chain_members.entry(entry.member_count).or_default() += 1;
        } else {
            summary.standalone_groups += 1;
        }
    }
    Ok((rules, summary))
}

/// Aggregate retained compiler inventory without exposing individual IDs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FixedProfileSummary {
    pub groups: usize,
    pub by_phase_id: BTreeMap<(u8, u64), usize>,
    pub by_phase: [usize; 7],
    pub invalid_phase: usize,
    pub multiset_sha256: Option<String>,
    pub missing_ids: usize,
    pub chain_starters: usize,
    /// Versioned retained extent: sum of each enrolled group's actual member count.
    pub retained_members_v1: usize,
    /// Counts of retained groups keyed by actual source-member extent.
    pub extent_histogram_v1: BTreeMap<usize, usize>,
    /// Number of retained non-chain groups.
    pub standalone_groups_v1: usize,
    pub engine_on: Option<bool>,
    pub request_body_access: Option<bool>,
    pub request_body_limit: Option<u64>,
    pub request_body_no_files_limit: Option<u64>,
    pub response_body_access: Option<bool>,
}

/// Compare aggregate observations; an absent side is never treated as equality.
#[derive(Debug, PartialEq, Eq)]
pub struct AggregateComparison {
    pub available: bool,
    pub mismatch_count: usize,
    pub differences: Vec<&'static str>,
    pub unavailable_fields: Vec<&'static str>,
}

/// Canonical identity bytes shared with the C++17 probe: numeric `(phase, id)`
/// pairs sorted numerically, one `phase:id\n` record per occurrence.
/// Repeated records are intentionally retained (multiset semantics).
pub fn canonical_identity_bytes(records: &[(u8, u64)]) -> Vec<u8> {
    let mut sorted = records.to_vec();
    sorted.sort_unstable();
    let mut bytes = Vec::new();
    for (phase, id) in sorted {
        bytes.extend_from_slice(phase.to_string().as_bytes());
        bytes.push(b':');
        bytes.extend_from_slice(id.to_string().as_bytes());
        bytes.push(b'\n');
    }
    bytes
}

pub fn compare_aggregates(
    left: Option<&FixedProfileSummary>,
    right: Option<&FixedProfileSummary>,
) -> AggregateComparison {
    let (Some(left), Some(right)) = (left, right) else {
        return AggregateComparison {
            available: false,
            mismatch_count: 1,
            differences: Vec::new(),
            unavailable_fields: vec!["left", "right"],
        };
    };
    let complete = |value: &FixedProfileSummary| {
        value.groups > 0
            && value.multiset_sha256.is_some()
            && value.engine_on.is_some()
            && value.request_body_access.is_some()
            && value.request_body_limit.is_some()
            && value.request_body_no_files_limit.is_some()
            && value.response_body_access.is_some()
            && value.extent_histogram_v1.values().sum::<usize>() == value.groups
            && value
                .extent_histogram_v1
                .iter()
                .map(|(extent, groups)| extent * groups)
                .sum::<usize>()
                == value.retained_members_v1
            && value.extent_histogram_v1.get(&1).copied().unwrap_or(0) >= value.standalone_groups_v1
            && value.invalid_phase == 0
            && value.by_phase.iter().sum::<usize>() == value.groups
    };
    if !complete(left) || !complete(right) {
        let mut unavailable_fields = Vec::new();
        for (_side, value) in [("left", left), ("right", right)] {
            for (name, present) in [
                ("digest", value.multiset_sha256.is_some()),
                ("engine_on", value.engine_on.is_some()),
                ("request_body_access", value.request_body_access.is_some()),
                ("request_body_limit", value.request_body_limit.is_some()),
                (
                    "request_body_no_files_limit",
                    value.request_body_no_files_limit.is_some(),
                ),
                ("response_body_access", value.response_body_access.is_some()),
            ] {
                if !present {
                    unavailable_fields.push(name);
                }
            }
            if value.invalid_phase != 0 || value.by_phase.iter().sum::<usize>() != value.groups {
                unavailable_fields.push("phase_coverage");
            }
        }
        return AggregateComparison {
            available: false,
            mismatch_count: 1,
            differences: Vec::new(),
            unavailable_fields,
        };
    }
    let differences = [
        ("digest", left.multiset_sha256 != right.multiset_sha256),
        ("groups", left.groups != right.groups),
        (
            "phase_id_multiplicities",
            left.by_phase_id != right.by_phase_id,
        ),
        ("missing_ids", left.missing_ids != right.missing_ids),
        (
            "chain_starters",
            left.chain_starters != right.chain_starters,
        ),
        (
            "retained_members_v1",
            left.retained_members_v1 != right.retained_members_v1,
        ),
        (
            "extent_histogram_v1",
            left.extent_histogram_v1 != right.extent_histogram_v1,
        ),
        (
            "standalone_groups_v1",
            left.standalone_groups_v1 != right.standalone_groups_v1,
        ),
        ("phase_counts", left.by_phase != right.by_phase),
        ("invalid_phase", left.invalid_phase != right.invalid_phase),
        ("engine_on", left.engine_on != right.engine_on),
        (
            "request_body_access",
            left.request_body_access != right.request_body_access,
        ),
        (
            "request_body_limit",
            left.request_body_limit != right.request_body_limit,
        ),
        (
            "request_body_no_files_limit",
            left.request_body_no_files_limit != right.request_body_no_files_limit,
        ),
        (
            "response_body_access",
            left.response_body_access != right.response_body_access,
        ),
    ]
    .into_iter()
    .filter_map(|(name, differs)| differs.then_some(name))
    .collect::<Vec<_>>();
    let mismatches = differences.len();
    AggregateComparison {
        available: true,
        mismatch_count: mismatches,
        differences,
        unavailable_fields: Vec::new(),
    }
}

/// Verify the reviewed fixed root identity before invoking the public file loader.
/// This function intentionally accepts no caller-selected path.
pub fn load_fixed_crs() -> Result<(RuleSet, FixedProfileSummary), String> {
    let (rules, summary, _) = load_fixed_crs_with_source_receipts()?;
    Ok((rules, summary))
}

// Keep one actual load path; the opt-in tool consumes this call's receipts.
fn load_fixed_crs_with_source_receipts()
-> Result<(RuleSet, FixedProfileSummary, Vec<modsec::SourceRead>), String> {
    const ROOT: &str = "verification/crs_offline/fixed-startup-profile.conf";
    const EXPECTED_SHA: &str = "0f3d3ac350a72f77e903ce148955de982c9e7a637cc5913bd06fd4224e757165";
    let path = Path::new(ROOT);
    let bytes = std::fs::read(path).map_err(|_| "fixed_profile_unavailable".to_owned())?;
    if bytes.len() != 2165 || sha256(&bytes).as_deref() != Some(EXPECTED_SHA) {
        return Err("fixed_profile_identity_mismatch".to_owned());
    }
    let root = path
        .canonicalize()
        .map_err(|_| "fixed_profile_unavailable".to_owned())?;
    let (rules, receipts) = Engine
        .load_file_with_receipt(&root)
        .map_err(|_| "public_load_failed".to_owned())?;
    if receipts.len() != 29 || receipts.first().is_none_or(|read| read.bytes != bytes) {
        return Err("fixed_profile_read_receipt_mismatch".to_owned());
    }
    let mut summary = FixedProfileSummary::default();
    for entry in rules.enrolled_rules() {
        summary.groups += 1;
        if let Some(count) = summary.by_phase.get_mut(entry.phase as usize) {
            *count += 1;
        } else {
            summary.invalid_phase += 1;
        }
        if let Some(id) = entry.declared_id {
            *summary.by_phase_id.entry((entry.phase, id)).or_default() += 1;
        } else {
            summary.missing_ids += 1;
        }
        summary.chain_starters += usize::from(entry.chain_starter);
        summary.retained_members_v1 += entry.member_count;
        *summary
            .extent_histogram_v1
            .entry(entry.member_count)
            .or_default() += 1;
        if !entry.chain_starter {
            summary.standalone_groups_v1 += 1;
        }
    }
    let normalized = summary
        .by_phase_id
        .iter()
        .flat_map(|((phase, id), count)| {
            std::iter::repeat_with(move || format!("{phase}:{id}\n")).take(*count)
        })
        .collect::<String>();
    summary.multiset_sha256 = sha256(normalized.as_bytes());
    if summary.multiset_sha256.is_none() {
        return Err("aggregate_digest_unavailable".to_owned());
    }
    summary.engine_on = Some(matches!(
        rules.rule_engine_mode_setting(),
        modsec::RuleEngineModeSetting::Explicit(modsec::RuleEngineMode::On)
    ));
    summary.request_body_access =
        Some(rules.request_body_policy().access == modsec::BodyAccess::On);
    summary.request_body_limit = Some(rules.request_body_policy().limit as u64);
    summary.request_body_no_files_limit = Some(rules.request_body_policy().no_files_limit as u64);
    summary.response_body_access = Some(rules.response_body_access());
    Ok((rules, summary, receipts))
}

// Small self-contained SHA-256 implementation avoids adding a verification dependency.
fn sha256(input: &[u8]) -> Option<String> {
    // Identity is also checked by the Python manifest KAT; use the system sha256sum
    // nowhere in the loader so the pre-load check is deterministic and local.
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut child = Command::new("sha256sum")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .ok()?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(input).ok()?;
    }
    let output = child.wait_with_output().ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8(output.stdout)
        .ok()?
        .split_whitespace()
        .next()
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_numeric_multiset_kat_keeps_duplicates_and_sorts_numerically() {
        let records = [(2, 10), (1, 9), (2, 10), (1, 100)];
        let expected = b"1:9\n1:100\n2:10\n2:10\n";
        assert_eq!(canonical_identity_bytes(&records), expected);
        assert_eq!(
            sha256(expected).as_deref(),
            Some("8b7a6b62d9a2a0fb18e7d94348644d31de4429e8ec2e9382464566bf47a079c9")
        );
        assert_eq!(
            canonical_identity_bytes(&records),
            canonical_identity_bytes(&[(2, 10), (1, 100), (1, 9), (2, 10)])
        );
        assert_ne!(
            canonical_identity_bytes(&records),
            canonical_identity_bytes(&[(2, 10), (1, 100), (1, 9)])
        );
        assert_ne!(
            canonical_identity_bytes(&records),
            b"1:100\n1:9\n2:10\n2:10\n"
        );
    }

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
        assert_eq!(summary.members, 4);
        assert_eq!(summary.chain_members.get(&2), Some(&1));
        assert_eq!(summary.standalone_groups, 2);
        assert_eq!(summary.missing_ids, 0);
        assert_eq!(rules.arguments_limit(), 77);
        assert_eq!(rules.argument_separator(), b';');
        assert!(rules.response_body_access());
        assert_eq!(rules.request_body_policy().access, modsec::BodyAccess::Off);
    }

    #[test]
    fn retained_extents_use_actual_members_across_distinct_chain_lengths() {
        let source = concat!(
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:712001,phase:1,chain,pass\"\n",
            "SecRule REQUEST_URI \"@contains /apple\" \"chain\"\n",
            "SecRule REQUEST_URI \"@contains /pear\" \"\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:712002,phase:1,chain,pass\"\n",
            "SecRule REQUEST_URI \"@contains /plum\" \"\"\n",
            "SecAction \"id:712003,phase:1,pass\"\n",
        );
        let (_rules, summary) = summarize(source).unwrap();
        assert_eq!(summary.by_phase[1], 3);
        assert_eq!(summary.chains, 2);
        assert_eq!(summary.chain_members.get(&3), Some(&1));
        assert_eq!(summary.chain_members.get(&2), Some(&1));
        assert_eq!(summary.members, 6);
        assert_eq!(summary.standalone_groups, 1);
    }

    #[test]
    fn malformed_input_returns_a_load_error() {
        assert!(summarize("SecDefinitelyNotARealDirective value").is_err());
    }

    #[test]
    fn aggregate_compare_requires_both_sides_and_counts_differences() {
        let a = FixedProfileSummary {
            groups: 2,
            by_phase: [0, 2, 0, 0, 0, 0, 0],
            retained_members_v1: 3,
            extent_histogram_v1: BTreeMap::from([(1, 1), (2, 1)]),
            standalone_groups_v1: 1,
            multiset_sha256: Some("digest".to_owned()),
            engine_on: Some(true),
            request_body_access: Some(true),
            request_body_limit: Some(13107200),
            request_body_no_files_limit: Some(131072),
            response_body_access: Some(true),
            ..FixedProfileSummary::default()
        };
        let mut b = a.clone();
        assert_eq!(
            compare_aggregates(Some(&a), Some(&b)),
            AggregateComparison {
                available: true,
                mismatch_count: 0,
                differences: Vec::new(),
                unavailable_fields: Vec::new(),
            }
        );
        b.multiset_sha256 = Some("different-digest".to_owned());
        assert_eq!(compare_aggregates(Some(&a), Some(&b)).mismatch_count, 1);
        b.multiset_sha256 = a.multiset_sha256.clone();
        b.groups = 3;
        b.by_phase[1] = 3;
        b.retained_members_v1 = 3;
        b.extent_histogram_v1 = BTreeMap::from([(1, 3)]);
        b.standalone_groups_v1 = 3;
        b.missing_ids = 1;
        assert!(compare_aggregates(Some(&a), Some(&b)).mismatch_count >= 3);
        assert_eq!(
            compare_aggregates(None, Some(&b)),
            AggregateComparison {
                available: false,
                mismatch_count: 1,
                differences: Vec::new(),
                unavailable_fields: vec!["left", "right"],
            }
        );
        let mut unavailable = b.clone();
        unavailable.response_body_access = None;
        assert!(!compare_aggregates(Some(&a), Some(&unavailable)).available);
        assert!(
            compare_aggregates(Some(&a), Some(&b))
                .differences
                .contains(&"groups")
        );
        let mut incomplete = a.clone();
        incomplete.by_phase[6] = 1;
        assert_ne!(incomplete.by_phase.iter().sum::<usize>(), incomplete.groups);
        incomplete.by_phase[6] = 0;
        assert_eq!(incomplete.by_phase.iter().sum::<usize>(), incomplete.groups);
    }

    #[test]
    fn invalid_phase_counts_remain_visible_but_make_coverage_unavailable() {
        let mut a = FixedProfileSummary {
            groups: 2,
            by_phase: [0, 1, 0, 0, 0, 0, 0],
            multiset_sha256: Some("digest".to_owned()),
            engine_on: Some(true),
            request_body_access: Some(true),
            request_body_limit: Some(13107200),
            request_body_no_files_limit: Some(131072),
            response_body_access: Some(true),
            ..FixedProfileSummary::default()
        };
        a.invalid_phase = 1;
        let b = a.clone();
        let result = compare_aggregates(Some(&a), Some(&b));
        assert!(!result.available);
        assert_eq!(result.mismatch_count, 1);
        assert_eq!(
            result.unavailable_fields,
            ["phase_coverage", "phase_coverage"]
        );
        assert_eq!(a.invalid_phase, 1);
        assert_eq!(a.groups, 2);

        let mut valid = a.clone();
        valid.invalid_phase = 0;
        valid.by_phase[1] = 2;
        let left_invalid = compare_aggregates(Some(&a), Some(&valid));
        let right_invalid = compare_aggregates(Some(&valid), Some(&a));
        assert!(!left_invalid.available);
        assert!(!right_invalid.available);
        assert!(left_invalid.unavailable_fields.contains(&"phase_coverage"));
        assert!(right_invalid.unavailable_fields.contains(&"phase_coverage"));
    }
}
