use modsec::{Engine, Outcome, Request};
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "modsec-final-action-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const HISTORICAL: &str = "SecRuleEngine On\nSecRule REQUEST_METHOD \\\n  \"@streq POST\" \"id:76124,phase:1,deny,status:403\n";

fn assert_effect(rules: &modsec::RuleSet) {
    let outcome = rules
        .transaction(Request::new("POST"))
        .process_request_headers()
        .unwrap();
    assert_eq!(
        outcome,
        Outcome::Deny {
            status: 403,
            rule_id: 76124
        }
    );
    let control = rules
        .transaction(Request::new("GET"))
        .process_request_headers()
        .unwrap();
    assert_eq!(control, Outcome::Continue);
}

#[test]
fn historical_continued_unterminated_action_loads_and_takes_effect_directly() {
    let rules = Engine
        .load(HISTORICAL)
        .expect("historical native-accepted fixture loads");
    assert_effect(&rules);
}

#[test]
fn historical_continued_unterminated_action_loads_and_takes_effect_from_include() {
    let fixture = Fixture::new();
    fs::write(fixture.0.join("child.conf"), HISTORICAL).unwrap();
    fs::write(fixture.0.join("main.conf"), "Include child.conf\n").unwrap();
    let rules = Engine
        .load_file(fixture.0.join("main.conf"))
        .expect("included fixture loads");
    assert_effect(&rules);
}

#[test]
fn final_continued_action_is_consistent_between_memory_and_file_sources() {
    let fixture = Fixture::new();
    let path = fixture.0.join("rules.conf");
    for ending in ["", "\n", "\r\n"] {
        let source = HISTORICAL.trim_end_matches('\n').to_owned() + ending;
        fs::write(&path, source.as_bytes()).unwrap();
        let memory = Engine.load(&source).expect("memory source loads");
        let file = Engine.load_file(&path).expect("file source loads");
        assert_effect(&memory);
        assert_effect(&file);
    }
}

#[test]
fn continued_terminal_messages_match_for_file_and_memory_eof_endings() {
    let labels = ["quince-8!#2", "pomelo.note_6!", "rambutan", "guava,durian"];
    let fixture = Fixture::new();
    let path = fixture.0.join("rules.conf");

    for prefix_ending in ["\n", "\r\n"] {
        for ending in ["", "\n", "\r\n"] {
            for label in labels {
                let id = 87421;
                let source = format!(
                    "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq PATCH\" \"id:87501,phase:1,pass,log,msg:'apple',setvar:tx.fruit=pear\"\nSecRule REQUEST_URI \"@streq /orchard\" \"id:87502,phase:1,pass,log,msg:'plum'\"\nSecRule TX:fruit \"@streq pear\" \"id:87503,phase:1,pass,log,msg:'readback'\"\nSecRule REQUEST_METHOD \\{prefix_ending}  \"@streq PATCH\" \"id:{id},phase:1,pass,log,msg:'{label}\"{ending}",
                );
                fs::write(&path, source.as_bytes()).unwrap();
                for rules in [
                    Engine.load(&source).expect("continued memory rule loads"),
                    Engine.load_file(&path).unwrap_or_else(|error| {
                        panic!(
                            "continued file rule loads for {label:?}, prefix={prefix_ending:?}, ending={ending:?}: {error}"
                        )
                    }),
                ] {
                    let terminal_message = format!("{label}\"{ending}");
                    let mut matched = rules.transaction(Request::with_uri(b"PATCH", b"/orchard"));
                    assert_eq!(matched.process_request_headers().unwrap(), Outcome::Continue);
                    assert_eq!(
                        matched.messages().iter().map(|m| (m.rule_id, m.message.as_deref())).collect::<Vec<_>>(),
                        [
                            (87501, Some("apple")),
                            (87502, Some("plum")),
                            (87503, Some("readback")),
                            (id, Some(terminal_message.as_str())),
                        ]
                    );
                    assert!(matched.messages().iter().all(|message| message.logdata.is_none()));

                    let mut missed = rules.transaction(Request::with_uri(b"GET", b"/orchard"));
                    assert_eq!(missed.process_request_headers().unwrap(), Outcome::Continue);
                    assert_eq!(missed.messages().iter().map(|m| (m.rule_id, m.message.as_deref())).collect::<Vec<_>>(), [(87502, Some("plum"))]);

                    let mut fresh = rules.transaction(Request::with_uri(b"PATCH", b"/orchard"));
                    fresh.process_request_headers().unwrap();
                    assert_eq!(
                        fresh.messages().iter().map(|m| (m.rule_id, m.message.as_deref())).collect::<Vec<_>>(),
                        [
                            (87501, Some("apple")),
                            (87502, Some("plum")),
                            (87503, Some("readback")),
                            (id, Some(terminal_message.as_str())),
                        ]
                    );
                }
            }
        }
    }
}

#[test]
fn public_minimal_continued_message_loads_and_reads_back_from_both_sources() {
    const SOURCE: &str = "SecRuleEngine On\nSecRule REQUEST_METHOD \\\n  \"@streq PATCH\" \"id:87421,phase:1,pass,log,msg:'quince-8!#2\"";
    let fixture = Fixture::new();
    let path = fixture.0.join("public-minimal.conf");
    fs::write(&path, SOURCE.as_bytes()).unwrap();

    for rules in [
        Engine
            .load(SOURCE)
            .expect("public minimal memory rule loads"),
        Engine
            .load_file(&path)
            .expect("public minimal file rule loads"),
    ] {
        for method in ["PATCH", "GET", "PATCH"] {
            let mut transaction = rules.transaction(Request::new(method));
            assert_eq!(
                transaction.process_request_headers().unwrap(),
                Outcome::Continue
            );
            if method == "PATCH" {
                assert_eq!(transaction.messages().len(), 1);
                assert_eq!(transaction.messages()[0].rule_id, 87421);
                assert_eq!(
                    transaction.messages()[0].message.as_deref(),
                    Some("quince-8!#2\"")
                );
                assert!(transaction.messages()[0].logdata.is_none());
            } else {
                assert!(transaction.messages().is_empty());
            }
        }
    }
}

#[test]
fn continued_terminal_message_remains_eligible_at_included_file_eof() {
    let fixture = Fixture::new();
    let child = fixture.0.join("child.conf");
    let root = fixture.0.join("root.conf");
    fs::write(
        &child,
        "SecRuleEngine On\nSecRule REQUEST_METHOD \\\n  \"@streq GET\" \"id:76210,phase:1,pass,log,msg:'quince-8!#2\"",
    )
    .unwrap();
    fs::write(&root, "Include child.conf\n").unwrap();

    let rules = Engine.load_file(&root).expect("included file rule loads");
    let mut matched = rules.transaction(Request::new("GET"));
    assert_eq!(
        matched.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(matched.messages().len(), 1);
    assert_eq!(
        matched.messages()[0].message.as_deref(),
        Some("quince-8!#2\"\n")
    );

    let malformed = fixture.0.join("malformed.conf");
    fs::write(
        &malformed,
        "SecRuleEngine On\nSecRule REQUEST_METHOD \\\n  \"@streq GET\" \"id:76211,phase:1,pass,log,unknown:1,msg:'quince-8!#2\"",
    )
    .unwrap();
    let error = Engine
        .load_file(&malformed)
        .expect_err("unknown action rejected");
    assert!(error.to_string().contains("malformed.conf"));
    assert!(error.to_string().contains("unsupported action `unknown`"));
}

#[test]
fn earlier_unrelated_include_ending_is_not_appended_to_terminal_child_label() {
    let fixture = Fixture::new();
    fs::write(fixture.0.join("empty.conf"), "# harmless comment\r\n").unwrap();
    fs::write(
        fixture.0.join("terminal.conf"),
        "SecRuleEngine On\nSecRule REQUEST_METHOD \\\n  \"@streq GET\" \"id:76212,phase:1,pass,log,msg:'feijoa-95!\"",
    )
    .unwrap();
    fs::write(
        fixture.0.join("root.conf"),
        "Include empty.conf\r\nInclude terminal.conf\n",
    )
    .unwrap();

    let rules = Engine
        .load_file(fixture.0.join("root.conf"))
        .expect("terminal child rule loads after unrelated include");
    let mut matched = rules.transaction(Request::new("GET"));
    assert_eq!(
        matched.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(matched.messages().len(), 1);
    assert_eq!(matched.messages()[0].rule_id, 76212);
    assert_eq!(
        matched.messages()[0].message.as_deref(),
        Some("feijoa-95!\"\n")
    );
    let mut fresh = rules.transaction(Request::new("GET"));
    fresh.process_request_headers().unwrap();
    assert_eq!(
        fresh.messages()[0].message.as_deref(),
        Some("feijoa-95!\"\n")
    );
}

#[test]
fn unrelated_earlier_include_endings_do_not_contaminate_terminal_labels() {
    let fixture = Fixture::new();
    let root = fixture.0.join("root.conf");
    let empty = fixture.0.join("empty.conf");
    let terminal = fixture.0.join("terminal.conf");
    // Exercise comments, blank files, physical CRLF/LF and the real final
    // Include terminator independently; none belongs to terminal.conf.
    for (index, (earlier, earlier_include_ending, final_include_ending)) in [
        ("# ordinary comment\r\n", "\r\n", "\n"),
        ("# second harmless comment\n", "\n", "\r\n"),
        ("", "\r\n", ""),
    ]
    .into_iter()
    .enumerate()
    {
        fs::write(&empty, earlier.as_bytes()).unwrap();
        fs::write(
            &terminal,
            format!("SecRuleEngine On\nSecRule REQUEST_METHOD \\\n  \"@streq GET\" \"id:{},phase:1,pass,log,msg:'feijoa-95!\"", 76213 + index).as_bytes(),
        )
        .unwrap();
        fs::write(
            &root,
            format!("Include empty.conf{earlier_include_ending}Include terminal.conf{final_include_ending}").as_bytes(),
        )
        .unwrap();
        let rules = Engine
            .load_file(&root)
            .expect("synthetic included rules load");
        for method in ["GET", "POST"] {
            let mut tx = rules.transaction(Request::new(method));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            if method == "GET" {
                assert_eq!(tx.messages().len(), 1);
                assert_eq!(tx.messages()[0].rule_id, 76213 + index as u64);
                assert_eq!(
                    tx.messages()[0].message.as_deref(),
                    Some(format!("feijoa-95!\"{final_include_ending}").as_str())
                );
            } else {
                assert!(tx.messages().is_empty());
            }
        }
    }
}

#[test]
fn continued_unterminated_action_preserves_message_and_tag_effects() {
    let source = "SecRuleEngine On\nSecRule REQUEST_METHOD \\\n  \"@streq POST\" \"id:76126,phase:1,deny,status:403,msg:'ripe pear',tag:'fruit:pear'\n";
    let rules = Engine.load(source).expect("labeled continued rule loads");
    let mut transaction = rules.transaction(Request::new("POST"));
    assert_eq!(
        transaction.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 76126
        }
    );
    let messages = transaction.messages();
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].message.as_deref(), Some("ripe pear"));
    assert_eq!(messages[0].tags, ["fruit:pear"]);
}

#[test]
fn single_and_continued_final_action_delimiter_variants_load_and_take_effect() {
    for (index, (continued, newline)) in
        [(false, false), (false, true), (true, false), (true, true)]
            .into_iter()
            .enumerate()
    {
        let id = 76130 + index as u64;
        let continuation = if continued { " \\\n  " } else { " " };
        let newline = if newline { "\n" } else { "" };
        let source = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD{continuation}\"@streq POST\" \"id:{id},phase:1,deny,status:403{newline}"
        );
        let rules = Engine
            .load(&source)
            .expect("native-accepted terminal delimiter variant");
        let outcome = rules
            .transaction(Request::new("POST"))
            .process_request_headers()
            .unwrap();
        assert_eq!(
            outcome,
            Outcome::Deny {
                status: 403,
                rule_id: id
            }
        );
    }
}

#[test]
fn continued_unterminated_action_does_not_accept_an_unknown_action() {
    let typo = "SecRuleEngine On\nSecRule REQUEST_METHOD \\\n  \"@streq POST\" \"id:76125,phase:1,deny,status:403,typo:1\n";
    let error = Engine
        .load(typo)
        .expect_err("unknown action remains invalid");
    assert!(
        error.to_string().contains("unsupported action `typo`"),
        "{error}"
    );
}

#[test]
fn terminal_unmatched_msg_label_preserves_native_eof_effect_for_memory_and_file_sources() {
    let labels = [
        "pear!#1",
        "citrus.note-4!",
        "kiwi",
        "🥝李",
        "AbC7",
        "Z9x2",
        "17",
        "204",
        "梨",
        "桃",
        "манго",
        "банан",
        "🍐",
        "🍒",
        "A🍐",
        "桃🍒",
        "梨、桃",
        "梨！桃",
        "梨★桃",
        "piña",
        "梨‍桃",
    ];
    for (newline, label) in ["\n", "\r\n"]
        .into_iter()
        .flat_map(|newline| labels.into_iter().map(move |label| (newline, label)))
    {
        let source = format!(
            "SecRuleEngine On{newline}SecRule REQUEST_METHOD \"@streq GET\" \"id:98641,phase:1,pass,log,msg:'{label}\""
        );
        for rules in [
            Engine
                .load(&source)
                .unwrap_or_else(|error| panic!("terminal in-memory label {label:?}: {error}")),
            {
                let fixture = Fixture::new();
                let path = fixture.0.join("rules.conf");
                fs::write(&path, &source).unwrap();
                Engine.load_file(&path).expect("terminal file rule")
            },
        ] {
            let mut matched = rules.transaction(Request::new("GET"));
            assert_eq!(
                matched.process_request_headers().unwrap(),
                Outcome::Continue
            );
            assert_eq!(matched.messages().len(), 1);
            assert_eq!(
                matched.messages()[0].message.as_deref(),
                Some(&format!("{label}\"")[..])
            );
            let mut missed = rules.transaction(Request::new("POST"));
            assert_eq!(missed.process_request_headers().unwrap(), Outcome::Continue);
            assert!(missed.messages().is_empty());
        }
    }

    // Ordinary punctuation follows the scanner's free-text byte class, not
    // an enumerated set of fruit-name characters.
    for ending in ["", "\n", "\r\n"] {
        // Both original public reproducers remain executable permanent checks.
        for label in ["pear!#1", "citrus.note-4!"] {
            let source = format!(
                "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:98641,phase:1,pass,log,msg:'{label}\"{ending}"
            );
            for rules in [
                Engine
                    .load(&source)
                    .expect("punctuation terminal label in memory"),
                {
                    let fixture = Fixture::new();
                    let path = fixture.0.join("rules.conf");
                    fs::write(&path, &source).unwrap();
                    Engine
                        .load_file(&path)
                        .expect("punctuation terminal label in file")
                },
            ] {
                let mut hit = rules.transaction(Request::new("GET"));
                hit.process_request_headers().unwrap();
                assert_eq!(hit.messages().len(), 1);
                assert_eq!(
                    hit.messages()[0].message.as_deref(),
                    Some(&format!("{label}\"{ending}")[..])
                );
                let mut miss = rules.transaction(Request::new("POST"));
                miss.process_request_headers().unwrap();
                assert!(miss.messages().is_empty());
                let mut fresh = rules.transaction(Request::new("GET"));
                fresh.process_request_headers().unwrap();
                assert_eq!(
                    fresh.messages()[0].message.as_deref(),
                    Some(&format!("{label}\"{ending}")[..])
                );
            }
        }
    }
}

#[test]
fn terminal_message_recovery_does_not_apply_with_a_final_newline_or_following_rule() {
    let terminal = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:98641,phase:1,pass,log,msg:'kiwi\"";
    for ending in ["", "\n", "\r\n"] {
        let rules = Engine
            .load(&format!("{terminal}{ending}"))
            .expect("terminal message recovery accepts exact physical EOF suffix");
        let mut matched = rules.transaction(Request::new("GET"));
        matched.process_request_headers().unwrap();
        assert_eq!(
            matched.messages()[0].message.as_deref(),
            Some(&format!("kiwi\"{ending}")[..])
        );
    }
    let followed_by_declaration =
        format!("{terminal}\nSecRule REQUEST_METHOD \"@streq POST\" \"id:98643,phase:1,pass,log\"");
    assert!(Engine.load(&followed_by_declaration).is_err());

    let complete = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:98641,phase:1,pass,log,msg:'kiwi'\"\nSecRule REQUEST_METHOD \"@streq POST\" \"id:98642,phase:1,pass,log,msg:'pear'\"";
    let rules = Engine
        .load(complete)
        .expect("following declaration remains separate");
    let mut transaction = rules.transaction(Request::new("POST"));
    assert_eq!(
        transaction.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        transaction
            .messages()
            .iter()
            .map(|message| message.message.as_deref())
            .collect::<Vec<_>>(),
        [Some("pear")]
    );
}

#[test]
fn included_terminal_label_uses_parent_physical_line_ending() {
    let fixture = Fixture::new();
    let child = fixture.0.join("fruit.conf");
    let root = fixture.0.join("root.conf");
    let child_text = "SecRuleEngine On\nSecRule REQUEST_METHOD \\\n \"@streq GET\" \"id:91305,phase:1,pass,log,msg:'bilberry-7!\"";
    fs::write(&child, child_text.as_bytes()).unwrap();

    for ending in ["", "\n", "\r\n"] {
        fs::write(&root, format!("Include {}{ending}", child.display())).unwrap();
        let rules = Engine
            .load_file(&root)
            .expect("included terminal label loads");
        let mut hit = rules.transaction(Request::new("GET"));
        assert_eq!(hit.process_request_headers().unwrap(), Outcome::Continue);
        let expected = format!("bilberry-7!\"{ending}");
        assert_eq!(hit.messages().len(), 1);
        assert_eq!(
            hit.messages()[0].message.as_deref(),
            Some(expected.as_str())
        );
        let mut miss = rules.transaction(Request::new("POST"));
        assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
        assert!(miss.messages().is_empty());
    }
}

#[test]
fn included_terminal_label_accumulates_child_and_parent_endings() {
    let fixture = Fixture::new();
    let child = fixture.0.join("fruit.conf");
    let root = fixture.0.join("root.conf");
    let rule = "SecRule REQUEST_METHOD \\
 \"@streq PUT\" \"id:98103,phase:1,pass,log,setvar:tx.late=medlar,msg:'elderberry-42!\"";
    for child_ending in ["", "\n", "\r\n"] {
        fs::write(&child, format!("{rule}{child_ending}").as_bytes()).unwrap();
        for parent_ending in ["", "\n", "\r\n"] {
            fs::write(
                &root,
                format!(
                    "SecRuleEngine On\nInclude {}{parent_ending}",
                    child.display()
                ),
            )
            .unwrap();
            let rules = Engine
                .load_file(&root)
                .expect("terminal included rule loads");
            let mut hit = rules.transaction(Request::new("PUT"));
            assert_eq!(hit.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(
                hit.messages()[0].message.as_deref(),
                Some(format!("elderberry-42!\"{child_ending}{parent_ending}").as_str())
            );
            let mut miss = rules.transaction(Request::new("POST"));
            assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
            assert!(miss.messages().is_empty());
        }
    }
}
