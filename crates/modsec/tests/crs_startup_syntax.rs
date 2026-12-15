//! Component conformance tests against pinned, unmodified CRS startup examples.
//!
//! The load-only smoke records the current first public-loader diagnostics; it
//! does not claim target-rule execution or semantic CRS compatibility.

use modsec::{
    Engine, action_list, lexer, phrase::PhraseMatcher, source_map::SourceMap, statement,
    target_list,
};
use std::path::Path;

const CRS: &str = "/opt/owasp-crs-4.31.0";

/// Loads the intact multipart CRS rule file through the public loader only.
#[test]
#[ignore = "requires configured /opt/owasp-crs-4.31.0 fixtures"]
fn public_loader_smoke_for_intact_request_922() {
    let path = Path::new(CRS).join("rules/REQUEST-922-MULTIPART-ATTACK.conf");
    let result = Engine.load_file(&path);
    println!("intact REQUEST-922 load: {}", path.display());
    match &result {
        Ok(_) => println!("result: loaded"),
        Err(error) => println!("first actual load error: {error}"),
    }
    // This is a load diagnostic, not an assertion that this partial engine
    // supports every directive in the full CRS rule file.
}

/// The intact REQUEST-949 file contains actionless chain continuations. Keep
/// this load-only diagnostic tied to the pinned upstream source.
#[test]
#[ignore = "requires configured /opt/owasp-crs-4.31.0 fixtures"]
fn public_loader_smoke_for_intact_request_949() {
    let path = Path::new(CRS).join("rules/REQUEST-949-BLOCKING-EVALUATION.conf");
    let result = Engine.load_file(&path);
    println!("intact REQUEST-949 load: {}: {result:?}", path.display());
    assert!(result.is_ok(), "intact REQUEST-949 should load: {result:?}");
}

/// Measures the real public loader against the intact configured CRS tree.
/// This is not a claim that all included directives have execution semantics.
#[test]
#[ignore = "requires configured /opt/owasp-crs-4.31.0 fixtures"]
fn public_loader_smoke_for_intact_setup_and_lexically_included_rules() {
    let dir = std::env::temp_dir().join(format!("modsec-crs-load-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let config = dir.join("crs.conf");
    std::fs::write(
        &config,
        format!("Include {CRS}/crs-setup.conf.example\nInclude {CRS}/rules/*.conf\n"),
    )
    .unwrap();
    let result = Engine.load_file(&config);
    let setup_920 = dir.join("setup-920.conf");
    std::fs::write(
        &setup_920,
        format!("Include {CRS}/crs-setup.conf.example\nInclude {CRS}/rules/REQUEST-920-PROTOCOL-ENFORCEMENT.conf\n"),
    )
    .unwrap();
    let setup_922 = dir.join("setup-922.conf");
    std::fs::write(
        &setup_922,
        format!("Include {CRS}/crs-setup.conf.example\nInclude {CRS}/rules/REQUEST-922-MULTIPART-ATTACK.conf\n"),
    )
    .unwrap();
    let setup_920_result = Engine.load_file(&setup_920);
    let setup_922_result = Engine.load_file(&setup_922);
    let response_980 = Engine.load_file(Path::new(CRS).join("rules/RESPONSE-980-CORRELATION.conf"));
    let request_920 =
        Engine.load_file(Path::new(CRS).join("rules/REQUEST-920-PROTOCOL-ENFORCEMENT.conf"));
    let request_922 =
        Engine.load_file(Path::new(CRS).join("rules/REQUEST-922-MULTIPART-ATTACK.conf"));
    println!("public Engine::load_file config: {}", config.display());
    println!("scope: intact setup plus lexical rules/*.conf expansion");
    println!(
        "intact RESPONSE-980-CORRELATION.conf: {}",
        if response_980.is_ok() {
            "loaded"
        } else {
            "rejected"
        }
    );
    println!(
        "intact REQUEST-920-PROTOCOL-ENFORCEMENT.conf: {}",
        if request_920.is_ok() {
            "loaded"
        } else {
            "rejected"
        }
    );
    println!("intact REQUEST-922-MULTIPART-ATTACK.conf: {request_922:?}");
    println!(
        "intact setup + REQUEST-920 load: {}",
        if setup_920_result.is_ok() {
            "loaded"
        } else {
            "rejected"
        }
    );
    println!(
        "intact setup + REQUEST-922 load: {}",
        if setup_922_result.is_ok() {
            "loaded"
        } else {
            "rejected"
        }
    );
    match &result {
        Ok(_) => println!("result: loaded"),
        Err(error) => println!("first actual load error: {error}"),
    }
    for relative in [
        "rules/REQUEST-901-INITIALIZATION.conf",
        "rules/REQUEST-911-METHOD-ENFORCEMENT.conf",
    ] {
        let file_result = Engine.load_file(Path::new(CRS).join(relative));
        println!(
            "individual intact file {relative}: {}",
            match &file_result {
                Ok(_) => "loaded".to_owned(),
                Err(error) => format!("{error}"),
            }
        );
    }
    assert!(
        matches!(
            result,
            Err(modsec::SourceError::RuleAt { ref path, ref source })
                if path.ends_with("REQUEST-949-BLOCKING-EVALUATION.conf")
                    && source.line() == 222
                    && source.to_string().contains("malformed rule action list")
        ),
        "unexpected first public-loader result: {result:?}"
    );
    assert!(
        setup_920_result.is_ok(),
        "intact setup + REQUEST-920 did not load"
    );
    assert!(response_980.is_ok(), "intact RESPONSE-980 did not load");
    std::fs::remove_dir_all(dir).unwrap();
}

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

/// Full pinned exercise. This is intentionally opt-in: normal cargo tests work
/// without the external CRS checkout. Every logical statement is attempted,
/// including statements following a malformed or unsupported one.
#[test]
#[ignore = "requires /opt/owasp-crs-4.31.0; run cargo test -p modsec --test crs_startup_syntax -- --ignored --nocapture"]
fn reports_full_pinned_crs_syntax_coverage() {
    let root = Path::new(CRS);
    let mut files = vec![root.join("crs-setup.conf.example")];
    let mut rules: Vec<_> = std::fs::read_dir(root.join("rules"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "conf"))
        .collect();
    rules.sort();
    assert_eq!(rules.len(), 27, "pinned rules file inventory changed");
    files.extend(rules);
    let mut total = 0usize;
    let mut covered = 0usize;
    let mut rejected = Vec::new();
    for path in &files {
        let text = std::fs::read_to_string(path).unwrap();
        let map = SourceMap::new(&text);
        for logical in map.logical_lines() {
            let input = logical.text().trim();
            if input.is_empty() || input.starts_with('#') {
                continue;
            }
            total += 1;
            let parsed = lexer::lex(input).map(|_| ());
            let result = if let Err(error) = parsed {
                Err(format!("lexer byte {}", error.span.start))
            } else if input.starts_with("SecRule ") {
                statement::parse(input)
                    .and_then(|rule| {
                        target_list::parse(rule.targets)
                            .map_err(|e| statement::ParseError { offset: e.offset })?;
                        if !rule.actions.is_empty() {
                            let inner = &rule.actions[1..rule.actions.len() - 1];
                            action_list::parse(inner)
                                .map_err(|e| statement::ParseError { offset: e.offset })?;
                        }
                        Ok(())
                    })
                    .map_err(|e| format!("SecRule/target/action parser byte {}", e.offset))
            } else if input.starts_with("SecAction ") {
                statement::parse_action(input)
                    .and_then(|action| {
                        action_list::parse(&action.actions[1..action.actions.len() - 1])
                            .map(|_| ())
                            .map_err(|e| statement::ParseError { offset: e.offset })
                    })
                    .map_err(|e| format!("SecAction parser byte {}", e.offset))
            } else {
                statement::parse_directive(input)
                    .map(|_| ())
                    .map_err(|e| format!("directive parser byte {}", e.offset))
            };
            match result {
                Ok(()) => covered += 1,
                Err(cause) => {
                    let pos = logical.map_span(0..0, &map).unwrap().start;
                    rejected.push(format!(
                        "{}:{}:{}: {} [{}]",
                        path.display(),
                        pos.line,
                        pos.column,
                        cause,
                        input
                    ));
                }
            }
        }
    }
    eprintln!(
        "CRS syntax exercise: files={} logical_statements={} covered={} rejected={}",
        files.len(),
        total,
        covered,
        total - covered
    );
    for item in &rejected {
        eprintln!("REJECTED {item}");
    }
    assert_eq!(files.len(), 28, "pinned file inventory changed");
    assert_eq!(total, 806, "pinned logical statement inventory changed");
    assert_eq!(covered, total, "syntax parser rejected pinned statements");
    assert!(
        rejected.is_empty(),
        "unexpected syntax rejections: {rejected:?}"
    );
}

/// Load the intact assigned file through the public source-loading API.
#[test]
#[ignore = "requires pinned /opt/owasp-crs-4.31.0"]
fn intact_request_999_common_exceptions_after_public_load_diagnostic() {
    let path = Path::new(CRS).join("rules/REQUEST-999-COMMON-EXCEPTIONS-AFTER.conf");
    let result = Engine.load_file(&path);
    println!(
        "intact public Engine::load_file {}: {result:?}",
        path.display()
    );
    assert!(path.exists(), "pinned source fixture must be present");
}

/// Compile actual pinned CRS phrase operators through the generated statement
/// parser and the phrase matcher, resolving data paths from each rule file.
#[test]
#[ignore = "requires /opt/owasp-crs-4.31.0; run cargo test -p modsec --test crs_startup_syntax -- --ignored --nocapture"]
fn compiles_pinned_crs_phrase_sources_with_rule_file_context() {
    let root = Path::new(CRS);
    let mut files: Vec<_> = std::fs::read_dir(root.join("rules"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "conf"))
        .collect();
    files.sort();
    let mut operators = 0usize;
    let mut inline_operators = 0usize;
    let mut total_patterns = 0usize;
    let mut unique_data_files = std::collections::BTreeSet::new();
    for path in &files {
        let text = std::fs::read_to_string(path).unwrap();
        let map = SourceMap::new(&text);
        for logical in map.logical_lines() {
            let line = logical.text().trim();
            if !line.starts_with("SecRule ") {
                continue;
            }
            let Ok(rule) = statement::parse(line) else {
                continue;
            };
            let quoted = rule.operator;
            let Some(inner) = quoted.strip_prefix('"').and_then(|s| s.strip_suffix('"')) else {
                continue;
            };
            // Negation is a SecRule operator prefix, not a different phrase
            // source. Count and compile the underlying source for both forms.
            let inner = inner.strip_prefix('!').unwrap_or(inner);
            if let Some(operand) = inner.strip_prefix("@pm ") {
                let matcher = PhraseMatcher::compile(operand)
                    .unwrap_or_else(|error| panic!("{}: {operand}: {error}", path.display()));
                assert!(matcher.is_match(operand.as_bytes()));
                inline_operators += 1;
                continue;
            }
            let Some(operand) = inner
                .strip_prefix("@pmFromFile ")
                .or_else(|| inner.strip_prefix("@pmf "))
            else {
                continue;
            };
            let operand = operand.trim();
            let matcher = PhraseMatcher::from_file_relative_to(operand, path)
                .unwrap_or_else(|error| panic!("{}: {operand}: {error}", path.display()));
            assert!(!matcher.is_empty());
            total_patterns += matcher.len();
            unique_data_files.insert(path.parent().unwrap().join(operand));
            operators += 1;
        }
    }
    eprintln!(
        "Pinned CRS phrase conformance: rules={} inline_operators={} file_operators={} data_files={} patterns_compiled={}",
        files.len(),
        inline_operators,
        operators,
        unique_data_files.len(),
        total_patterns
    );
    assert!(operators > 0);
    assert!(inline_operators > 0);
    assert!(total_patterns >= operators);
}
