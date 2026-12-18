// Rule-origin and enrollment metadata regressions share one integration-test binary.
#[path = "rule_origin/compiled_metadata_native_fixtures.rs"]
mod compiled_metadata_native_fixtures;
#[path = "rule_origin/component_signature.rs"]
mod component_signature;
#[path = "rule_origin/enrolled_chain_extent.rs"]
mod enrolled_chain_extent;
#[path = "rule_origin/enrolled_rules.rs"]
mod enrolled_rules;
#[path = "rule_origin/gap_0001_second_case.rs"]
mod gap_0001_second_case;
#[path = "rule_origin/idless_standalone_action.rs"]
mod idless_standalone_action;

// Configuration-loading suites share this binary while retaining their source
// files and module names, so individual test filters remain stable.
#[path = "load_configuration_cases/composed_sources.rs"]
mod composed_sources;
#[path = "configuration_loading/final_unterminated_continued_action.rs"]
mod final_unterminated_continued_action;
#[path = "configuration_loading/load_error_ranges.rs"]
mod load_error_ranges;
#[path = "load_configuration_cases/load_sources.rs"]
mod load_sources;
#[path = "configuration_loading/load_syntax.rs"]
mod load_syntax;
#[path = "configuration_loading/memory_include.rs"]
mod memory_include;
#[path = "configuration_loading/memory_source.rs"]
mod memory_source;
#[path = "configuration_loading/source_map.rs"]
mod source_map;
#[path = "configuration_loading/t1403_shared_config.rs"]
mod t1403_shared_config;
#[path = "configuration_loading/terminal_unfinished_chain.rs"]
mod terminal_unfinished_chain;

use modsec::{Engine, RuleLabelLookup, RuleSeverityOrigin, Severity};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

#[test]
fn inspects_finalized_static_labels_without_runtime_expansion() {
    let engine = Engine;
    let source = concat!(
        "SecDefaultAction \"phase:1,pass,log,msg:'inherited'\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:70101,phase:1,pass,logdata:'raw=%{REQUEST_METHOD}',tag:pear,tag:apple,ver:v1,rev:r2\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:70102,phase:1,pass,msg:'fruit-banana',tag:banana\"\n",
    );
    let first = engine.load(source).unwrap();
    let second = engine
        .load("SecRule REQUEST_METHOD \"@streq GET\" \"id:70101,phase:2,pass,msg:'fresh'\"")
        .unwrap();
    match first.rule_label(70101) {
        RuleLabelLookup::Rule(label) => {
            assert_eq!(label.phase, 1);
            assert_eq!(label.message, Some("inherited"));
            assert_eq!(label.logdata, Some("raw=%{REQUEST_METHOD}"));
            assert_eq!(label.tags, ["pear", "apple"]);
            assert_eq!(label.version, Some("v1"));
            assert_eq!(label.revision, Some("r2"));
            assert_eq!(label.severity, None);
            assert_eq!(label.effective_severity, None);
            assert_eq!(label.severity_origin, RuleSeverityOrigin::Absent);
            assert_eq!((label.accuracy, label.maturity), (None, None));
        }
        other => panic!("unexpected result: {other:?}"),
    }
    assert!(
        matches!(first.rule_label(70102), RuleLabelLookup::Rule(label) if label.message == Some("fruit-banana"))
    );
    assert_eq!(first.rule_label(99999), RuleLabelLookup::Unknown);
    assert!(
        matches!(second.rule_label(70101), RuleLabelLookup::Rule(label) if label.phase == 2 && label.message == Some("fresh"))
    );
    let error = engine.load("SecRule this is malformed").unwrap_err();
    assert_eq!(error.kind(), modsec::LoadErrorKind::Syntax);
}

#[test]
fn enrolled_declarations_join_duplicate_actions_to_their_own_origins() {
    use modsec::ConfigSource;
    let units = [
        ConfigSource::new(
            "fruit-a.conf",
            "SecAction \"id:77001,phase:1,pass,nolog,msg:'apple'\"\nSecAction \"phase:1,pass,nolog,msg:'anonymous'\"\n",
        ),
        ConfigSource::new(
            "fruit-b.conf",
            "SecAction \"id:77001,phase:1,pass,nolog,msg:'pear'\"\n",
        ),
    ];
    let rules = Engine.load_sources(&units).unwrap();
    let rows: Vec<_> = rules.enrolled_declarations().collect();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].label.message, Some("apple"));
    assert_eq!(
        rows[0].origin.unwrap().path(),
        std::path::Path::new("fruit-a.conf")
    );
    assert_eq!(rows[0].origin.unwrap().line(), 1);
    assert_eq!(rows[1].enrollment.declared_id, None);
    assert_eq!(rows[1].label.message, Some("anonymous"));
    assert_eq!(rows[1].origin.unwrap().line(), 2);
    assert_eq!(rows[2].label.message, Some("pear"));
    assert_eq!(
        rows[2].origin.unwrap().path(),
        std::path::Path::new("fruit-b.conf")
    );
    assert_eq!(rows[2].origin.unwrap().line(), 1);
    let memory = Engine
        .load("SecAction \"id:77001,phase:1,pass,nolog,msg:'plum'\"")
        .unwrap();
    let row = memory.enrolled_declarations().next().unwrap();
    assert_eq!(row.label.message, Some("plum"));
    assert!(row.origin.is_none());
}

#[test]
fn enrolled_declarations_keep_duplicate_rules_and_chain_starters_positional() {
    use modsec::ConfigSource;
    let sources = [
        ConfigSource::new(
            "fruit-rules-a.conf",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:77011,phase:1,pass,nolog,msg:'apple',chain\"\nSecRule REQUEST_URI \"@streq /fruit\" \"nolog\"\n",
        ),
        ConfigSource::new(
            "fruit-rules-b.conf",
            "SecAction \"id:77011,phase:1,pass,nolog,msg:'pear'\"\n",
        ),
    ];
    let rules = Engine.load_sources(&sources).unwrap();
    let rows: Vec<_> = rules.enrolled_declarations().collect();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].enrollment.declared_id, Some(77011));
    assert_eq!(rows[0].enrollment.member_count, 2);
    assert_eq!(rows[0].label.message, Some("apple"));
    assert_eq!(
        rows[0].origin.unwrap().path(),
        std::path::Path::new("fruit-rules-a.conf")
    );
    assert_eq!(rows[0].origin.unwrap().line(), 1);
    assert_eq!(rows[1].enrollment.declared_id, Some(77011));
    assert_eq!(rows[1].label.message, Some("pear"));
    assert_eq!(
        rows[1].origin.unwrap().path(),
        std::path::Path::new("fruit-rules-b.conf")
    );
    assert_eq!(rows[1].origin.unwrap().line(), 1);
    assert!(matches!(rules.rule_label(77011), RuleLabelLookup::Rule(_)));
}

#[test]
fn readback_keeps_explicit_and_late_phase_default_metadata_distinct() {
    let rules = Engine.load(concat!(
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:70110,phase:1,pass,severity:WARNING,accuracy:'7',maturity:'8'\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:70111,phase:1,pass\"\n",
        "SecDefaultAction \"phase:1,pass,severity:4\"\n",
    )).unwrap();
    assert!(
        matches!(rules.rule_label(70110), RuleLabelLookup::Rule(label)
        if label.severity == Some(&Severity::Warning)
            && label.effective_severity == Some(&Severity::Warning)
            && label.severity_origin == RuleSeverityOrigin::Explicit
            && (label.accuracy, label.maturity) == (Some(7), Some(8)))
    );
    assert!(
        matches!(rules.rule_label(70111), RuleLabelLookup::Rule(label)
        if label.severity.is_none()
            && label.effective_severity == Some(&Severity::Numeric(4))
            && label.severity_origin == RuleSeverityOrigin::PhaseDefault
            && label.accuracy.is_none() && label.maturity.is_none())
    );
    let mut a = rules.transaction(modsec::Request::new("GET"));
    let mut b = rules.transaction(modsec::Request::new("POST"));
    a.process_request_headers().unwrap();
    b.process_request_headers().unwrap();
    assert_eq!(a.messages().len(), 2);
    assert!(b.messages().is_empty());
}

#[test]
fn late_phase_defaults_match_retained_records_across_phases_and_transactions() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_URI \"@streq /apple\" \"id:184606,phase:1,pass,log,tag:'plum'\"\n",
            "SecRule REQUEST_URI \"@streq /apple\" \"id:184607,phase:2,pass,log,tag:'plum'\"\n",
            "SecDefaultAction \"phase:1,pass,log,msg:'banana',logdata:'peach',severity:4,tag:'kiwi'\"\n",
            "SecDefaultAction \"phase:2,pass,log,msg:'mango',logdata:'melon',severity:2,tag:'fig'\"\n",
        ))
        .unwrap();

    for (id, phase, message, logdata, severity, tags) in [
        (184606, 1, "banana", "peach", 4, ["kiwi", "plum"]),
        (184607, 2, "mango", "melon", 2, ["fig", "plum"]),
    ] {
        assert!(matches!(rules.rule_label(id), RuleLabelLookup::Rule(label)
            if label.phase == phase
                && label.message == Some(message)
                && label.logdata == Some(logdata)
                && label.severity.is_none()
                && label.effective_severity == Some(&Severity::Numeric(severity))
                && label.severity_origin == RuleSeverityOrigin::PhaseDefault
                && label.tags == tags));
    }

    for _ in 0..2 {
        let mut tx = rules.transaction(modsec::Request::with_uri(b"GET", b"/apple"));
        tx.process_request_headers().unwrap();
        let phase_one = &tx.messages()[0];
        assert_eq!(phase_one.rule_id, 184606);
        assert_eq!(phase_one.message.as_deref(), Some("banana"));
        assert_eq!(phase_one.logdata.as_deref(), Some("peach"));
        assert_eq!(phase_one.severity, Some(Severity::Numeric(4)));
        assert_eq!(phase_one.tags, ["kiwi", "plum"]);

        tx.process_request_body().unwrap();
        let phase_two = &tx.messages()[1];
        assert_eq!(phase_two.rule_id, 184607);
        assert_eq!(phase_two.message.as_deref(), Some("mango"));
        assert_eq!(phase_two.logdata.as_deref(), Some("melon"));
        assert_eq!(phase_two.severity, Some(Severity::Numeric(2)));
        assert_eq!(phase_two.tags, ["fig", "plum"]);
    }
}

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "modsec-rule-origin-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn file_rule_origins_follow_typed_ids_and_include_locations() {
    let fixture = Fixture::new();
    let root = fixture.0.join("root.conf");
    let child = fixture.0.join("child.conf");
    fs::write(
        &child,
        "# child header\n\nSecRule REQUEST_METHOD \"@streq POST\" \"phase:1,id:202,pass\"\n",
    )
    .unwrap();
    fs::write(
        &root,
        "SecRuleEngine On\n# root rule\nSecRule REQUEST_METHOD \"@streq GET\" \"id:101,phase:1,pass\"\nInclude child.conf\n",
    )
    .unwrap();

    let rules = Engine.load_file(&root).unwrap();
    let root_origin = rules.rule_origin(101).unwrap();
    assert_eq!(root_origin.path(), fs::canonicalize(&root).unwrap());
    assert_eq!(root_origin.line(), 3);
    let child_origin = rules.rule_origin(202).unwrap();
    assert_eq!(child_origin.path(), fs::canonicalize(&child).unwrap());
    assert_eq!(child_origin.line(), 3);
    assert_eq!(rules.rule_origin(999), None);

    let memory = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:303,phase:1,pass\"")
        .unwrap();
    assert_eq!(memory.rule_origin(303), None);
}

#[test]
fn terminal_unclosed_tag_is_retained_only_at_physical_rule_end() {
    let engine = Engine;
    for (ending, expected_ending) in [("", ""), ("\n", "\n"), ("\r\n", "\r\n")] {
        let source = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \\
 \"@streq PATCH\" \"id:97603,phase:1,pass,log,tag:'basket.note-68!\"{ending}"
        );
        let rules = engine
            .load(&source)
            .unwrap_or_else(|error| panic!("{error}: {source:?}"));
        assert!(
            matches!(rules.rule_label(97603), RuleLabelLookup::Rule(label)
            if label.tags == [format!("basket.note-68!\"{expected_ending}")])
        );
        let mut tx = rules.transaction(modsec::Request::with_uri(b"PATCH", b"/"));
        tx.process_request_headers().unwrap();
        assert!(tx.messages().iter().any(|message| message.rule_id == 97603
            && message.tags == [format!("basket.note-68!\"{expected_ending}")]));
        let mut fresh = rules.transaction(modsec::Request::with_uri(b"GET", b"/"));
        fresh.process_request_headers().unwrap();
        assert!(
            !fresh
                .messages()
                .iter()
                .any(|message| message.rule_id == 97603)
        );
    }
    assert!(engine.load("SecRule REQUEST_METHOD \"@streq PATCH\" \"id:97604,phase:1,pass,log,tag:'basket.note-68!'\"\n").is_ok());
    assert!(engine.load("SecRule REQUEST_METHOD \"@streq PATCH\" \"id:97605,phase:1,pass,log,tag:'basket note\"").is_ok());
}

#[cfg(test)]
mod terminal_tag_text_matrix {
    use super::*;
    use modsec::{Outcome, Request};

    const ORIGINAL: &str = "SecRuleEngine On\nSecRule REQUEST_METHOD \\\n \"@streq PATCH\" \"id:97603,phase:1,pass,log,tag:'basket.note-68!\"";

    fn assert_rule(source: &str, id: u64, tags: &[String]) {
        let rules = Engine
            .load(source)
            .unwrap_or_else(|error| panic!("{error}: {source:?}"));
        assert!(
            matches!(rules.rule_label(id), RuleLabelLookup::Rule(label) if label.tags == tags),
            "actual={:?} expected={tags:?} source={source:?}",
            rules.rule_label(id)
        );
        for method in ["PATCH", "POST", "PATCH"] {
            let mut tx = rules.transaction(Request::new(method));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            if method == "PATCH" {
                assert_eq!(tx.messages().len(), 1);
                assert_eq!(tx.messages()[0].rule_id, id);
                assert_eq!(tx.messages()[0].tags, tags);
                assert_eq!(tx.messages()[0].message, None);
                assert_eq!(tx.messages()[0].logdata, None);
            } else {
                assert!(tx.messages().is_empty());
            }
        }
    }

    #[test]
    fn exact_public_original_and_physical_line_endings() {
        assert_rule(ORIGINAL, 97603, &["basket.note-68!\"".into()]);
        for continuation in ["\n", "\r\n"] {
            for final_ending in ["", "\n", "\r\n"] {
                let source = format!(
                    "SecRuleEngine On\nSecRule REQUEST_METHOD \\{continuation} \"@streq PATCH\" \"id:97603,phase:1,pass,log,tag:'basket.note-68!\"{final_ending}"
                );
                let expected = format!("basket.note-68!\"{final_ending}");
                assert_rule(&source, 97603, &[expected]);
            }
        }
    }

    #[test]
    fn after_quote_padding_is_preserved_only_for_terminal_tag_recovery() {
        for (id, padding, ending) in [
            (97701, "\t", ""),
            (97702, "  ", "\n"),
            (97703, " \t ", "\r\n"),
        ] {
            let source = format!(
                "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:{id},phase:1,pass,log,tag:'hazel\"{padding}{ending}"
            );
            assert_rule(&source, id, &[format!("hazel\"{padding}{ending}")]);
        }

        let closed = "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:97704,phase:1,pass,log,tag:'apple'\" \t\n";
        assert_rule(closed, 97704, &["apple".into()]);
        let nonterminal = "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:97705,phase:1,pass,log,tag:'hazel\"\t\nSecRule REQUEST_METHOD \"@streq POST\" \"id:97706,phase:1,pass,log\"";
        assert!(Engine.load(nonterminal).is_err());
        let nonterminal_cr_run = "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:97708,phase:1,pass,log,tag:'hazel\"\t\r\r\nSecRule REQUEST_METHOD \"@streq POST\" \"id:97709,phase:1,pass,log\"";
        assert!(Engine.load(nonterminal_cr_run).is_err());
        let closed_before_next = "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:97710,phase:1,pass,log,tag:'apple'\"\t\r\r\nSecRule REQUEST_METHOD \"@streq POST\" \"id:97711,phase:1,pass,log,tag:'pear'\"";
        let rules = Engine.load(closed_before_next).unwrap();
        for (id, tag, method) in [(97710, "apple", "PATCH"), (97711, "pear", "POST")] {
            assert!(
                matches!(rules.rule_label(id), RuleLabelLookup::Rule(label) if label.tags == [tag])
            );
            let mut tx = rules.transaction(modsec::Request::new(method));
            tx.process_request_headers().unwrap();
            assert_eq!(
                tx.messages()
                    .iter()
                    .map(|message| message.rule_id)
                    .collect::<Vec<_>>(),
                [id]
            );
        }
        for malformed in ["tag:'hazel'roll\"\t", "tag:'hazel%roll\"\t"] {
            let source = format!(
                "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:97707,phase:1,pass,log,{malformed}\""
            );
            assert_eq!(
                Engine.load(&source).unwrap_err().kind(),
                modsec::LoadErrorKind::Syntax
            );
        }
    }

    #[test]
    fn terminal_tag_retains_bare_cr_and_extra_physical_blank_endings() {
        for (id, ending) in [
            (98101, "\r"),
            (98102, "\n\n"),
            (98103, "\r\n\r\n"),
            (98104, "\r\r"),
            (98105, "\n\n\n"),
            (98106, "\r\n\r\n\r\n"),
            (98107, "\n\r\n"),
            (98108, "\r\n\n\r"),
            (98109, "\n\r\n\r\n\r\r\n"),
        ] {
            let source = format!(
                "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:{id},phase:1,pass,log,tag:'pear\"\t{ending}"
            );
            let rules = Engine
                .load(&source)
                .unwrap_or_else(|error| panic!("terminal physical ending {ending:?}: {error}"));
            let expected = format!("pear\"\t{ending}");
            assert!(
                matches!(rules.rule_label(id), RuleLabelLookup::Rule(label) if label.tags == [expected.as_str()])
            );
            let mut tx = rules.transaction(Request::new("PATCH"));
            tx.process_request_headers().unwrap();
            assert_eq!(tx.messages()[0].tags[0], expected);
        }
        let mut id = 98120;
        for length in 1..=5 {
            for mask in 0..(1 << length) {
                let ending: String = (0..length)
                    .map(|bit| if mask & (1 << bit) == 0 { '\r' } else { '\n' })
                    .collect();
                let source = format!(
                    "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:{id},phase:1,pass,log,tag:'pear\"\t{ending}"
                );
                let rules = Engine
                    .load(&source)
                    .unwrap_or_else(|error| panic!("terminal physical ending {ending:?}: {error}"));
                let expected = format!("pear\"\t{ending}");
                assert!(
                    matches!(rules.rule_label(id), RuleLabelLookup::Rule(label) if label.tags == [expected.as_str()])
                );
                id += 1;
            }
        }
    }

    #[test]
    fn public_after_quote_tab_reproductions_retain_ordered_labels() {
        let original = concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:202001,phase:1,pass,log,msg:'Index',tag:'linen'\"\n",
            "SecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:202002,phase:1,pass,log,msg:'Labels',tag:'birch',tag:'birch',",
            "tag:'hazel\"\t",
        );
        let tags = vec![
            "birch".to_owned(),
            "birch".to_owned(),
            "hazel\"\t".to_owned(),
        ];
        let rules = Engine.load(original).unwrap();
        assert!(
            matches!(rules.rule_label(202002), RuleLabelLookup::Rule(label) if label.tags == tags)
        );
        let mut tx = rules.transaction(Request::new("OPTIONS"));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.messages()
                .iter()
                .map(|message| message.rule_id)
                .collect::<Vec<_>>(),
            [202001, 202002]
        );
        assert_eq!(tx.messages()[1].tags, tags);
        let mut miss = rules.transaction(Request::new("GET"));
        miss.process_request_headers().unwrap();
        assert!(miss.messages().is_empty());

        let minimal = concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:204103,phase:1,pass,log,tag:'hazel\"\t",
        );
        let rules = Engine.load(minimal).unwrap();
        assert!(
            matches!(rules.rule_label(204103), RuleLabelLookup::Rule(label) if label.tags == ["hazel\"\t"])
        );
        let mut tx = rules.transaction(Request::new("OPTIONS"));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.messages()
                .iter()
                .map(|message| message.rule_id)
                .collect::<Vec<_>>(),
            [204103]
        );
        let closed = "  SecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:204104,phase:1,pass,log,tag:'pear'\"  \t\r\n";
        let rules = Engine.load(closed).unwrap();
        assert!(
            matches!(rules.rule_label(204104), RuleLabelLookup::Rule(label) if label.tags == ["pear"])
        );
    }

    #[test]
    fn preserves_closed_duplicate_tag_order_and_rejects_nearby_errors() {
        let source = "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:97607,phase:1,pass,log,tag:'apple',tag:'pear'\"\n";
        assert_rule(source, 97607, &["apple".into(), "pear".into()]);
        for suffix in ["tag:'pear%", "fruitaction:'pear'"] {
            let src = format!(
                "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:97608,phase:1,pass,log,{suffix}\""
            );
            assert!(Engine.load(&src).is_err(), "{src}");
        }
    }

    #[test]
    fn terminal_tag_preserves_internal_ascii_spaces_and_quote_across_endings() {
        for ending in ["", "\n", "\r\n"] {
            let public_case = format!(
                "SecRule REQUEST_METHOD \\\n \"@streq PUT\" \"id:98742,phase:1,pass,log,tag:'tamarillo extra\"{ending}"
            );
            let public_rules = Engine.load(&public_case).unwrap();
            let public_tags = [format!("tamarillo extra\"{ending}")];
            assert!(
                matches!(public_rules.rule_label(98742), RuleLabelLookup::Rule(label) if label.tags == public_tags)
            );
            let mut hit = public_rules.transaction(Request::new("PUT"));
            hit.process_request_headers().unwrap();
            assert_eq!(hit.messages().len(), 1);
            assert_eq!(hit.messages()[0].rule_id, 98742);
            assert_eq!(hit.messages()[0].tags, public_tags);
            let mut miss = public_rules.transaction(Request::new("GET"));
            miss.process_request_headers().unwrap();
            assert!(miss.messages().is_empty());

            let source = format!(
                "SecRule REQUEST_METHOD \\\n \"@streq PATCH\" \"id:98741,phase:1,pass,log,msg:'Thursday',tag:'quince',tag:'quince',tag:'tamarillo extra\"{ending}"
            );
            let tags = [
                "quince".to_owned(),
                "quince".to_owned(),
                format!("tamarillo extra\"{ending}"),
            ];
            let rules = Engine.load(&source).unwrap();
            assert!(
                matches!(rules.rule_label(98741), RuleLabelLookup::Rule(label) if label.tags == tags)
            );
            let mut tx = rules.transaction(Request::new("PATCH"));
            tx.process_request_headers().unwrap();
            assert_eq!(tx.messages().len(), 1);
            assert_eq!(tx.messages()[0].message.as_deref(), Some("Thursday"));
            assert_eq!(tx.messages()[0].tags, tags);
            let mut fresh = rules.transaction(Request::new("POST"));
            fresh.process_request_headers().unwrap();
            assert!(fresh.messages().is_empty());
        }
        // Ordinary ASCII punctuation is text after the opening tag quote;
        // controls, macro-like percent and escapes stay outside recovery.
        for suffix in ["tag:'tamarillo%", "tag:'tamarillo\\textra"] {
            let source = format!(
                "SecRule REQUEST_METHOD \\\n \"@streq PUT\" \"id:98743,phase:1,pass,log,{suffix}\""
            );
            let error = Engine.load(&source).expect_err("non-ordinary tag spelling");
            assert_eq!(error.kind(), modsec::LoadErrorKind::Syntax, "{source:?}");
        }
    }

    #[test]
    fn earlier_complete_tag_prefixes_remain_ordered_before_terminal_literal() {
        for prefix in ["tag:'apple',", "tag:'apple',tag:'apple',"] {
            let source = format!(
                "SecRule REQUEST_METHOD \\\n \"@streq PATCH\" \"id:97603,phase:1,pass,log,{prefix}tag:'basket.note-68!\""
            );
            let mut expected: Vec<String> = prefix
                .matches("tag:'apple'")
                .map(|_| "apple".to_owned())
                .collect();
            expected.push("basket.note-68!\"".to_owned());
            assert_rule(&source, 97603, &expected);
        }
    }

    #[test]
    fn terminal_tag_punctuation_follows_literal_and_separator_boundaries() {
        // These ordinary label bytes are internal text after the opening
        // quote; comma is text there, but remains an action separator before
        // a subsequent complete tag action.
        for (id, label) in [
            (97631, "cedar:grove"),
            (97632, "cedar,grove"),
            (97633, "cedar::grove--north/east"),
            (97634, "cedar...grove__lot-7"),
            (97635, "cedar:grove,orchard/row"),
        ] {
            let source = format!(
                "SecRule REQUEST_METHOD \\\n \"@streq PATCH\" \"id:{id},phase:1,pass,log,tag:'{label}\""
            );
            assert_rule(&source, id, &[format!("{label}\"")]);
        }

        // Only a complete action boundary splits tags. Multiple separators
        // in the prefix and adjacent completed tags remain ordered.
        let source = "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:97636,phase:1,pass,log,tag:'cedar:row',tag:'cedar,grove:row\"";
        assert_rule(
            source,
            97636,
            &["cedar:row".into(), "cedar,grove:row\"".into()],
        );

        for tail in ["cedar%grove", "cedar\\\\grove", "cedar'grove"] {
            let source = format!(
                "SecRule REQUEST_METHOD \\\n \"@streq PATCH\" \"id:97637,phase:1,pass,log,tag:'{tail}\""
            );
            assert_eq!(
                Engine.load(&source).unwrap_err().kind(),
                modsec::LoadErrorKind::Syntax
            );
        }
    }

    #[test]
    fn terminal_tag_retains_horizontal_tabs_as_label_bytes() {
        for (id, label) in [
            (97638, "olive\tbranch"),
            (97639, "willow\t"),
            (97640, "maple  \t  grove"),
        ] {
            let source = format!(
                "SecRule REQUEST_METHOD \\
 \"@streq PATCH\" \"id:{id},phase:1,pass,log,tag:'{label}\""
            );
            assert_rule(&source, id, &[format!("{label}\"")]);
        }

        // Earlier completed tags and duplicates retain their position and bytes.
        let source = "SecRule REQUEST_METHOD \\
 \"@streq PATCH\" \"id:97642,phase:1,pass,log,tag:'pear',tag:'pear',tag:'birch\t\"";
        assert_rule(
            source,
            97642,
            &["pear".into(), "pear".into(), "birch\t\"".into()],
        );
    }

    #[test]
    fn designer_measured_53_synthetic_configurations_load_from_fresh_source() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../verification/gaps/terminal-tag-literal-001");
        let manifest = fs::read_to_string(root.join("manifest.txt")).unwrap()
            + &fs::read_to_string(root.join("supplement-manifest.txt")).unwrap();
        let mut count = 0;
        for row in manifest.lines() {
            let (input, _) = row.split_once('|').unwrap();
            let case = std::path::Path::new(input)
                .parent()
                .unwrap()
                .file_name()
                .unwrap();
            let path = root.join("inputs").join(case).join("root.conf");
            Engine.load_file(&path).unwrap_or_else(|error| {
                panic!("measured native-accepted fixture {case:?} failed: {error}")
            });
            count += 1;
        }
        assert_eq!(count, 53);
    }

    #[test]
    fn nested_file_endings_keep_containing_text_order() {
        let dir = std::env::temp_dir().join(format!(
            "modsec-tag-text-{}",
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).unwrap();
        for child in ["", "\n", "\r\n"] {
            for middle in ["", "\n", "\r\n"] {
                for root in ["", "\n", "\r\n"] {
                    fs::write(dir.join("child.conf"), format!("{ORIGINAL}{child}")).unwrap();
                    fs::write(
                        dir.join("middle.conf"),
                        format!("Include child.conf{middle}"),
                    )
                    .unwrap();
                    fs::write(dir.join("root.conf"), format!("Include middle.conf{root}")).unwrap();
                    let rules = Engine.load_file(dir.join("root.conf")).unwrap();
                    let expected = format!("basket.note-68!\"{child}{middle}{root}");
                    assert!(
                        matches!(rules.rule_label(97603), RuleLabelLookup::Rule(label) if label.tags == [expected.as_str()])
                    );
                }
            }
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn unrelated_prior_sibling_does_not_enter_terminal_tag() {
        let dir = std::env::temp_dir().join(format!(
            "modsec-tag-sibling-{}",
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("sibling.conf"), "# fruit comment\r\n").unwrap();
        fs::write(dir.join("child.conf"), ORIGINAL).unwrap();
        fs::write(
            dir.join("root.conf"),
            "Include sibling.conf\r\nInclude child.conf\n",
        )
        .unwrap();
        let rules = Engine.load_file(dir.join("root.conf")).unwrap();
        assert!(
            matches!(rules.rule_label(97603), RuleLabelLookup::Rule(label) if label.tags == ["basket.note-68!\"\n"])
        );
        fs::remove_dir_all(dir).unwrap();
    }
}

mod execution_occurrence {
    use super::Fixture;
    use modsec::{ConfigSource, Engine, Request};

    #[test]
    fn retained_origins_follow_executed_groups_not_ids_or_labels() {
        let fixture = Fixture::new();
        let a = fixture.0.join("apple.conf");
        let b = fixture.0.join("pear.conf");
        let first = concat!(
            "SecRuleEngine On\n",
            "SecAuditEngine Off\n",
            "SecRule REQUEST_METHOD \"@streq PUT\" \"id:741,phase:1,pass,log,msg:'fruit',chain\"\n",
            "SecRule REQUEST_URI \"@streq /orchard\" \"setvar:TX.fruit=pear\"\n",
        );
        let second = concat!(
            "SecAction \"id:741,phase:1,pass,log,msg:'fruit'\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:742,phase:1,pass,log,msg:'fruit'\"\n",
            "SecAction \"phase:1,pass,log,msg:'fruit'\"\n",
            "SecRule TX:fruit \"@streq pear\" \"id:743,phase:2,pass,log,msg:'fruit'\"\n",
        );
        std::fs::write(&a, first).unwrap();
        std::fs::write(&b, second).unwrap();
        let units = [ConfigSource::new(&a, first), ConfigSource::new(&b, second)];
        // Retain two live immutable generations and test them in the same order.
        let generations = [
            Engine.load_sources(&units).unwrap(),
            Engine.load_sources(&units).unwrap(),
        ];
        for rules in &generations {
            let legacy = rules.rule_origin(741).cloned();
            for (method, uri, expected) in [
                (
                    "PUT",
                    "/orchard",
                    vec![(&a, 3, 1), (&b, 1, 1), (&b, 3, 1), (&b, 4, 2)],
                ),
                ("GET", "/orchard", vec![(&b, 1, 1), (&b, 2, 1), (&b, 3, 1)]),
                ("PUT", "/basket", vec![(&b, 1, 1), (&b, 3, 1)]),
                (
                    "PUT",
                    "/orchard",
                    vec![(&a, 3, 1), (&b, 1, 1), (&b, 3, 1), (&b, 4, 2)],
                ),
            ] {
                let mut tx =
                    rules.transaction(Request::with_uri(method.as_bytes(), uri.as_bytes()));
                tx.process_request_headers().unwrap();
                tx.process_request_body().unwrap();
                assert_eq!(tx.messages().len(), expected.len());
                assert_eq!(tx.message_contexts().len(), expected.len());
                for (context, (path, line, phase)) in tx.message_contexts().iter().zip(expected) {
                    let origin = context.origin.as_ref().unwrap();
                    assert_eq!(
                        (&origin.path, origin.line, context.phase),
                        (path, line, phase)
                    );
                }
                assert!(
                    tx.messages()
                        .iter()
                        .all(|m| m.message.as_deref() == Some("fruit"))
                );
                assert_eq!(rules.rule_origin(741), legacy.as_ref());
            }
        }
        let memory = Engine.load(&format!("{first}{second}")).unwrap();
        let mut tx = memory.transaction(Request::with_uri(b"PUT", b"/orchard"));
        tx.process_request_headers().unwrap();
        tx.process_request_body().unwrap();
        assert_eq!(tx.messages().len(), 4);
        assert!(tx.message_contexts().iter().all(|c| c.origin.is_none()));
        assert!(
            Engine
                .load("SecAction \"phase:9,pass,log,msg:'fruit'\"")
                .is_err()
        );
    }
}

#[path = "rule_origin/closed_tag_cr.rs"]
mod closed_tag_cr;

mod terminal_tag_suffix_cases {
    use super::*;
    use modsec::{Outcome, Request};

    fn source(suffix: &str, following: &str) -> String {
        format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq HEAD\" \"id:61721,phase:1,pass,log,msg:'apple',tag:'pear'\"\nSecRule REQUEST_URI \"@streq /quince\" \"id:61722,phase:1,pass,log,msg:'peach',logdata:'cherry',tag:'grape',tag:'grape',tag:'nectarine\"{suffix}{following}"
        )
    }

    #[test]
    fn open_tag_text_and_comment_suffixes_preserve_literal_metadata_and_order() {
        for suffix in [
            " guava",
            "\tlychee",
            " .-!",
            "\n# mango\r\n",
            "\r\n# lychee\r\n",
        ] {
            let input = source(suffix, "");
            let rules = Engine.load(&input).unwrap();
            let expected = format!("nectarine\"{suffix}");
            assert!(
                matches!(rules.rule_label(61722), RuleLabelLookup::Rule(label)
                if label.tags == ["grape", "grape", expected.as_str()]
                    && label.message == Some("peach") && label.logdata == Some("cherry"))
            );
            for (method, uri, ids) in [
                ("HEAD", "/quince", vec![61721, 61722]),
                ("GET", "/quince", vec![61722]),
                ("HEAD", "/plum", vec![61721]),
                ("HEAD", "/quince", vec![61721, 61722]),
            ] {
                let mut tx =
                    rules.transaction(Request::with_uri(method.as_bytes(), uri.as_bytes()));
                assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                assert_eq!(
                    tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                    ids
                );
            }
        }
    }

    #[test]
    fn final_word_suffix_retains_file_receipt_origin_and_phase_metadata() {
        let dir = std::env::temp_dir().join(format!(
            "modsec-terminal-word-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).unwrap();
        for ending in ["\n", "\r\n"] {
            let input = source("\nplum", "").replace('\n', ending);
            let path = dir.join("fruit.conf");
            fs::write(&path, &input).unwrap();
            let (file_rules, receipt) = Engine.load_file_with_receipt(&path).unwrap();
            assert_eq!(receipt.len(), 1);
            assert_eq!(receipt[0].bytes, input.as_bytes());
            let canonical = fs::canonicalize(&path).unwrap();
            assert_eq!(receipt[0].resolved_path, canonical);
            let origin = file_rules.rule_origin(61722).unwrap();
            assert_eq!(origin.path(), canonical);
            assert_eq!(origin.line(), 3);
            let memory_rules = Engine.load(&input).unwrap();
            for rules in [&file_rules, &memory_rules] {
                let expected = format!("nectarine\"{ending}plum");
                assert!(
                    matches!(rules.rule_label(61722), RuleLabelLookup::Rule(label)
                    if label.tags == ["grape", "grape", expected.as_str()])
                );
                for (method, uri, ids) in [
                    ("HEAD", "/quince", vec![61721, 61722]),
                    ("GET", "/quince", vec![61722]),
                    ("HEAD", "/plum", vec![61721]),
                    ("HEAD", "/quince", vec![61721, 61722]),
                ] {
                    let mut tx =
                        rules.transaction(Request::with_uri(method.as_bytes(), uri.as_bytes()));
                    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                    assert_eq!(
                        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                        ids
                    );
                    for (message, context) in tx.messages().iter().zip(tx.message_contexts()) {
                        assert_eq!(context.phase, 1);
                        if message.rule_id == 61722 {
                            assert_eq!(message.tags, ["grape", "grape", expected.as_str()]);
                            assert_eq!(message.message.as_deref(), Some("peach"));
                            assert_eq!(message.logdata.as_deref(), Some("cherry"));
                        }
                        if std::ptr::eq(rules, &file_rules) {
                            let origin = context.origin.as_ref().unwrap();
                            assert_eq!(origin.path, canonical);
                            assert_eq!(origin.line, if message.rule_id == 61722 { 3 } else { 2 });
                        } else {
                            assert!(context.origin.is_none());
                        }
                    }
                }
            }
            for next in [
                "SecResponseBodyMimeTypesClear",
                "SecMarker peach",
                "SecRuleEngine On",
                "SecRule REQUEST_METHOD \"@streq GET\" \"id:61723,phase:1,pass,log,tag:'plum'\"",
            ] {
                let input = source(ending, next);
                fs::write(&path, &input).unwrap();
                assert!(Engine.load_file(&path).is_err());
                assert!(Engine.load(&input).is_err());
            }
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn declarations_after_open_tag_reject_but_closed_and_padding_controls_survive() {
        for next in [
            "SecMarker peach",
            "SecRuleEngine On",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:61723,phase:1,pass,log,tag:'plum'\"",
        ] {
            assert!(Engine.load(&source("\n", next)).is_err());
            let closed =
                source("", &format!("\n{next}")).replace("tag:'nectarine\"", "tag:'nectarine'\"");
            let rules = Engine.load(&closed).unwrap();
            assert!(
                matches!(rules.rule_label(61722), RuleLabelLookup::Rule(label)
                if label.tags == ["grape", "grape", "nectarine"])
            );
        }
        assert!(Engine.load(&source(" guava", "")).is_ok());
        assert!(Engine.load(&source("\r\n", "")).is_ok());
    }

    #[test]
    fn open_tag_word_with_final_newline_and_embedded_cr_are_literal() {
        for (suffix, expected) in [
            ("\nrambutan\n", "\nrambutan\n"),
            (" ram\rbutan", " ram\rbutan"),
        ] {
            for line_ending in ["\n", "\r\n"] {
                let input = source(suffix, "").replace('\n', line_ending);
                let rules = Engine.load(&input).unwrap();
                let expected = expected.replace('\n', line_ending);
                assert!(
                    matches!(rules.rule_label(61722), RuleLabelLookup::Rule(label)
                if label.tags.last().map(String::as_str) == Some(format!("nectarine\"{expected}").as_str()))
                );
            }
        }
    }
}

mod following_cr_word {
    use super::*;
    use modsec::{LoadErrorKind, Outcome, Request};

    #[test]
    fn following_word_keeps_cr_bytes_and_public_transaction_messages() {
        let dir = std::env::temp_dir().join(format!(
            "following-cr-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).unwrap();
        for separator in ["\n", "\r\n"] {
            for ending in ["", separator] {
                let source = format!(
                    "SecRuleEngine On{separator}SecRule REQUEST_METHOD \"@streq HEAD\" \"id:926401,phase:1,pass,log,msg:'pear'\"{separator}SecRule REQUEST_URI \"@streq /guava\" \"id:926402,phase:1,pass,log,msg:'lychee',tag:'apricot\"{separator}clem\rentine{ending}"
                );
                let child = dir.join("fruit.conf");
                fs::write(&child, &source).unwrap();
                let root = dir.join("root.conf");
                let include = "Include fruit.conf\n";
                fs::write(&root, include).unwrap();
                let text_rules = Engine.load(&source).unwrap();
                let file_rules = Engine.load_file(&child).unwrap();
                let include_rules = Engine.load_file(&root).unwrap();
                let memory_rules = Engine
                    .load_with_source_and_includes(include, &root)
                    .unwrap();
                for (rules, is_include, is_text) in [
                    (&text_rules, false, true),
                    (&file_rules, false, false),
                    (&include_rules, true, false),
                    (&memory_rules, true, false),
                ] {
                    let expected = format!(
                        "apricot\"{separator}clem\rentine{ending}{}",
                        if is_include { "\n" } else { "" }
                    );
                    for (method, uri, ids) in [
                        ("HEAD", "/guava", vec![926401, 926402]),
                        ("GET", "/guava", vec![926402]),
                        ("HEAD", "/melon", vec![926401]),
                        ("HEAD", "/guava", vec![926401, 926402]),
                    ] {
                        let mut tx =
                            rules.transaction(Request::with_uri(method.as_bytes(), uri.as_bytes()));
                        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                        assert_eq!(
                            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                            ids
                        );
                        for (m, c) in tx.messages().iter().zip(tx.message_contexts()) {
                            if m.rule_id == 926402 {
                                assert_eq!(m.tags, [expected.as_str()]);
                                assert_eq!(m.message.as_deref(), Some("lychee"));
                            }
                            if is_text {
                                assert!(c.origin.is_none());
                            } else {
                                let origin = c.origin.as_ref().unwrap();
                                assert_eq!(origin.path, fs::canonicalize(&child).unwrap());
                                assert_eq!(origin.line, if m.rule_id == 926401 { 2 } else { 3 });
                            }
                        }
                    }
                }
            }
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn ordinary_multiword_literal_suffix_is_inert_and_retains_bytes() {
        use modsec::ConfigSource;
        let dir = std::env::temp_dir().join(format!(
            "following-label-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).unwrap();
        for separator in ["\n", "\r\n"] {
            for ending in ["", separator] {
                for (phrase, padding) in [
                    ("blueberry", ""),
                    ("salak feijoa", " "),
                    ("jabuticaba\tlangsat", "\t"),
                ] {
                    let content = format!(
                        "SecRuleEngine On{separator}SecRule REQUEST_METHOD \"@streq PATCH\" \"id:926410,phase:1,pass,log,msg:'pear'\"{separator}SecRule REQUEST_URI \"@streq /guava\" \"id:926411,phase:1,pass,log,msg:'lychee',tag:'apricot\"{separator}SecFruit {phrase}{padding}{ending}"
                    );
                    let child = dir.join("fruit.conf");
                    fs::write(&child, content.as_bytes()).unwrap();
                    let root = dir.join("root.conf");
                    fs::write(&root, "Include fruit.conf\n").unwrap();
                    let prefix = "# mango\n";
                    let ordered = [
                        ConfigSource::new("prefix.conf", prefix),
                        ConfigSource::new(&child, &content),
                    ];
                    let text = Engine.load(&content).unwrap();
                    let file = Engine.load_file(&child).unwrap();
                    let included = Engine.load_file(&root).unwrap();
                    let layered = Engine.load_sources(&ordered).unwrap();
                    let expected =
                        format!("apricot\"{separator}SecFruit {phrase}{padding}{ending}");
                    for (rules, expected) in [
                        (&text, expected.clone()),
                        (&file, expected.clone()),
                        // Native-compatible Include expansion retains the root
                        // directive's physical newline after the child bytes.
                        (&included, format!("{expected}\n")),
                        (&layered, expected.clone()),
                    ] {
                        assert!(
                            matches!(rules.rule_label(926411), RuleLabelLookup::Rule(label)
                        if label.tags == [expected.as_str()] && label.message == Some("lychee"))
                        );
                        for (method, uri, ids) in [
                            ("PATCH", "/guava", vec![926410, 926411]),
                            ("GET", "/guava", vec![926411]),
                            ("PATCH", "/melon", vec![926410]),
                            ("GET", "/melon", vec![]),
                        ] {
                            let mut tx = rules
                                .transaction(Request::with_uri(method.as_bytes(), uri.as_bytes()));
                            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                            assert_eq!(
                                tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                                ids
                            );
                            if let Some(message) =
                                tx.messages().iter().find(|m| m.rule_id == 926411)
                            {
                                assert_eq!(message.tags, [expected.as_str()]);
                                assert_eq!(message.message.as_deref(), Some("lychee"));
                            }
                        }
                    }
                    let bad = format!("{content}{separator}SecRule REQUEST_METHOD");
                    let err = Engine.load(&bad).unwrap_err();
                    assert_eq!(err.kind(), LoadErrorKind::Syntax);
                    assert_eq!(err.diagnostic_range().unwrap().start.line, 4);
                }
            }
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn exact_public_literal_label_fixture_keeps_runtime_semantics() {
        use modsec::ConfigSource;
        let dir = std::env::temp_dir().join(format!(
            "public-literal-label-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).unwrap();
        for separator in ["\n", "\r\n"] {
            for ending in ["", separator] {
                let content = format!(
                    "SecRuleEngine On{separator}SecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:729201,phase:1,pass,log,msg:'kumquat',tag:'olive'\"{separator}SecRule REQUEST_URI \"@streq /pomelo\" \"id:729202,phase:1,pass,log,msg:'satsuma',logdata:'mulberry',tag:'fig',tag:'fig',tag:'tamarillo\"{separator}SecFruit blueberry{ending}"
                );
                let disclosed = match (separator, ending.is_empty()) {
                    ("\n", true) => include_bytes!(
                        "../../../verification/gaps/terminal-tag-literal-001/public-7802358045/lf-no-final-ending.conf"
                    )
                    .as_slice(),
                    ("\n", false) => include_bytes!(
                        "../../../verification/gaps/terminal-tag-literal-001/public-7802358045/lf-final-ending.conf"
                    )
                    .as_slice(),
                    ("\r\n", true) => include_bytes!(
                        "../../../verification/gaps/terminal-tag-literal-001/public-7802358045/crlf-no-final-ending.conf"
                    )
                    .as_slice(),
                    ("\r\n", false) => include_bytes!(
                        "../../../verification/gaps/terminal-tag-literal-001/public-7802358045/crlf-final-ending.conf"
                    )
                    .as_slice(),
                    _ => unreachable!(),
                };
                assert_eq!(content.as_bytes(), disclosed);
                let child = dir.join("lf-end-literal.conf");
                fs::write(&child, content.as_bytes()).unwrap();
                let root = dir.join("root.conf");
                fs::write(&root, "Include lf-end-literal.conf\n").unwrap();
                let prefix = "# mulberry\n";
                let ordered = [
                    ConfigSource::new("prefix.conf", prefix),
                    ConfigSource::new(&child, &content),
                ];
                for (rules, include_added_ending) in [
                    (Engine.load(&content).unwrap(), false),
                    (Engine.load_file(&child).unwrap(), false),
                    (Engine.load_file(&root).unwrap(), true),
                    (Engine.load_sources(&ordered).unwrap(), false),
                ] {
                    let mut expected = format!("tamarillo\"{separator}SecFruit blueberry{ending}");
                    if include_added_ending {
                        expected.push('\n');
                    }
                    assert!(matches!(
                        rules.rule_label(729202),
                        RuleLabelLookup::Rule(label)
                            if label.tags == ["fig", "fig", expected.as_str()]
                                && label.message == Some("satsuma")
                    ));
                    for (method, uri, ids) in [
                        ("OPTIONS", "/pomelo", vec![729201, 729202]),
                        ("GET", "/pomelo", vec![729202]),
                        ("OPTIONS", "/elsewhere", vec![729201]),
                        ("GET", "/elsewhere", vec![]),
                    ] {
                        let mut tx =
                            rules.transaction(Request::with_uri(method.as_bytes(), uri.as_bytes()));
                        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                        assert_eq!(
                            tx.messages()
                                .iter()
                                .map(|message| message.rule_id)
                                .collect::<Vec<_>>(),
                            ids
                        );
                        if let Some(message) = tx.messages().iter().find(|m| m.rule_id == 729202) {
                            assert_eq!(message.message.as_deref(), Some("satsuma"));
                            assert_eq!(message.logdata.as_deref(), Some("mulberry"));
                            assert_eq!(message.tags, ["fig", "fig", expected.as_str()]);
                        }
                    }
                }
                let malformed = format!("{content}{separator}SecRule REQUEST_METHOD");
                let error = Engine.load(&malformed).unwrap_err();
                assert_eq!(error.kind(), LoadErrorKind::Syntax);
                assert_eq!(error.diagnostic_range().unwrap().start.line, 4);
            }
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn adjacent_closed_rules_and_invalid_following_records_keep_boundaries() {
        for separator in ["\n", "\r\n"] {
            let first =
                "SecRule REQUEST_METHOD \"@streq HEAD\" \"id:926402,phase:1,pass,log,tag:'apricot";
            let second =
                "SecRule REQUEST_METHOD \"@streq HEAD\" \"id:926403,phase:1,pass,log,tag:'pear'\"";
            let closed = format!("{first}'\"{separator}{second}{separator}");
            let rules = Engine.load_with_source(&closed, "fruit.conf").unwrap();
            let mut tx = rules.transaction(Request::with_uri(b"HEAD", b"/guava"));
            tx.process_request_headers().unwrap();
            assert_eq!(
                tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                [926402, 926403]
            );
            assert_eq!(rules.rule_origin(926403).unwrap().line(), 2);
            for tail in [second, "SecRule REQUEST_METHOD"] {
                let source =
                    format!("{first}\"{separator}clem\rentine{separator}{tail}{separator}");
                let error = Engine.load(&source).unwrap_err();
                assert_eq!(error.kind(), LoadErrorKind::Syntax);
                assert!(error.diagnostic_range().is_some());
            }
            let malformed = format!("{first}'\"{separator}SecRule REQUEST_METHOD{separator}");
            let error = Engine.load(&malformed).unwrap_err();
            assert_eq!(error.kind(), LoadErrorKind::Syntax);
            assert_eq!(error.diagnostic_range().unwrap().start.line, 2);
        }
    }
}
#[path = "rule_origin/continued_terminal_tag.rs"]
mod continued_terminal_tag;

#[path = "configuration_loading/ordinary_action_diagnostics.rs"]
mod ordinary_action_diagnostics;

#[path = "configuration_loading/numeric_open_framing.rs"]
mod numeric_open_framing;

#[path = "configuration_loading/open_secaction_message.rs"]
mod open_secaction_message;
