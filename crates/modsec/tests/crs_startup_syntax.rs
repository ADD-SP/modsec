//! Component conformance tests against the pinned, unmodified CRS startup examples.
//!
//! These tests deliberately exercise syntax only; they do not claim that the
//! engine executes or semantically lowers these rules.

use modsec::{action_list, source_map::SourceMap, statement, target_list};
use std::path::Path;

const CRS: &str = "/opt/owasp-crs-4.31.0";

fn source(relative: &str) -> String {
    let path = Path::new(CRS).join(relative);
    assert!(
        path.is_file(),
        "pinned CRS fixture missing: {}",
        path.display()
    );
    std::fs::read_to_string(path).expect("read pinned CRS fixture")
}

fn actions<'a>(quoted: &'a str) -> Vec<action_list::Entry<'a>> {
    assert!(quoted.starts_with('"') && quoted.ends_with('"'));
    action_list::parse(&quoted[1..quoted.len() - 1]).expect("parse CRS action list")
}

#[test]
#[ignore = "requires the pinned §A CRS checkout; run with cargo test --test crs_startup_syntax -- --ignored"]
fn parses_actual_crs_900990_secaction_with_physical_spans() {
    let text = source("crs-setup.conf.example");
    let map = SourceMap::new(&text);
    let line = map
        .logical_lines()
        .into_iter()
        .find(|line| line.text().contains("id:900990"))
        .expect("SecAction 900990");
    let parsed = statement::parse_action(line.text()).expect("parse SecAction");
    assert!(line.text().starts_with("SecAction"));
    let entries = actions(parsed.actions);
    assert_eq!(
        entries.iter().map(|entry| entry.name).collect::<Vec<_>>(),
        ["id", "phase", "pass", "t", "nolog", "tag", "ver", "setvar"]
    );
    assert_eq!(entries[0].argument, Some("900990"));
    assert_eq!(entries[5].argument, Some("'OWASP_CRS'"));
    assert_eq!(entries[6].argument, Some("'OWASP_CRS/4.31.0'"));
    assert_eq!(entries[7].argument, Some("tx.crs_setup_version=4310"));
    let mapped = line
        .map_span(parsed.span, &map)
        .expect("map statement span");
    assert!(text[mapped.start.byte..mapped.end.byte].contains("SecAction"));
    assert!(mapped.start.line < mapped.end.line);
    let id_offset = line.text().find("id:900990").unwrap();
    let id_range = line.map_span(id_offset..id_offset + 9, &map).unwrap();
    assert_eq!(&text[id_range.start.byte..id_range.end.byte], "id:900990");
}

#[test]
#[ignore = "requires the pinned §A CRS checkout; run with cargo test --test crs_startup_syntax -- --ignored"]
fn parses_actual_crs_901120_and_901125_rules_end_to_end() {
    let text = source("rules/REQUEST-901-INITIALIZATION.conf");
    let map = SourceMap::new(&text);
    let lines = map.logical_lines();
    for (id, selector, operator) in [
        ("901120", "blocking_paranoia_level", "\"@eq 0\""),
        ("901125", "detection_paranoia_level", "\"@eq 0\""),
    ] {
        let line = lines
            .iter()
            .find(|line| line.text().contains(&format!("id:{id}")))
            .unwrap_or_else(|| panic!("SecRule {id}"));
        let rule = statement::parse(line.text()).expect("parse SecRule");
        assert_eq!(rule.targets, format!("&TX:{selector}"));
        assert_eq!(rule.operator, operator);
        let targets = target_list::parse(rule.targets).expect("parse target list");
        assert_eq!(targets.len(), 1);
        assert_eq!(
            (targets[0].variable, targets[0].selector),
            ("&TX", Some(selector))
        );
        let entries = actions(rule.actions);
        assert_eq!(
            entries.iter().map(|entry| entry.name).collect::<Vec<_>>(),
            ["id", "phase", "pass", "nolog", "tag", "ver", "setvar"]
        );
        assert_eq!(entries[0].argument, Some(id));
        assert_eq!(entries[1].argument, Some("1"));
        assert_eq!(entries[4].argument, Some("'OWASP_CRS'"));
        assert_eq!(entries[5].argument, Some("'OWASP_CRS/4.31.0'"));
        assert_eq!(entries[6].name, "setvar");
        let target_offset = line.text().find(rule.targets).unwrap();
        let target_range = line
            .map_span(
                target_offset + targets[0].span.start..target_offset + targets[0].span.end,
                &map,
            )
            .expect("map target span");
        assert_eq!(
            &text[target_range.start.byte..target_range.end.byte],
            rule.targets
        );
        let id_offset = line.text().find(&format!("id:{id}")).unwrap();
        let id_range = line
            .map_span(id_offset..id_offset + 3 + id.len(), &map)
            .unwrap();
        assert_eq!(
            &text[id_range.start.byte..id_range.end.byte],
            format!("id:{id}")
        );
        let range = line
            .map_span(rule.span.clone(), &map)
            .expect("map statement span");
        assert!(range.start.line < range.end.line);
    }
}

#[test]
fn parsers_reject_malformed_statement_target_and_action_forms() {
    for malformed in [
        "SecRule &TX:blocking_paranoia_level \"@eq 0\" \"id:901120\" trailing",
        "SecRule &TX: \"@eq 0\" \"id:901120\"",
        "SecAction \"id:900990,\"",
    ] {
        if malformed.starts_with("SecAction") {
            let parsed = statement::parse_action(malformed).expect("statement shape");
            assert!(action_list::parse(&parsed.actions[1..parsed.actions.len() - 1]).is_err());
        } else {
            if let Ok(parsed) = statement::parse(malformed) {
                assert!(
                    target_list::parse(parsed.targets).is_err(),
                    "accepted target in {malformed}"
                );
            }
        }
    }
    assert!(target_list::parse("&TX:").is_err());
    assert!(action_list::parse("id:901120,,phase:1").is_err());
    assert!(action_list::parse("id:'unterminated").is_err());
}
