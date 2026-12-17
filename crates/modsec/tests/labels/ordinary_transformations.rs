use modsec::{Engine, Header, Outcome, Request};

fn run(rule: &str, value: &[u8]) -> Outcome {
    let source = format!("SecRuleEngine On\n{rule}\n");
    let rules = Engine.load(&source).unwrap();
    let mut tx = rules.transaction(Request::with_uri(value, b"/"));
    tx.process_request_headers().unwrap()
}

#[test]
fn phase_default_and_explicit_hex_encode_compose_in_order() {
    // v3.0.17's rule log data for `Pear` is `50656172` after one hexEncode,
    // and `3530363536313732` after two. Match those projections through the
    // public engine rather than relying on transformation internals.
    let cases = [
        ("", "50656172", 234201),
        (
            "SecDefaultAction \"phase:1,pass,t:hexEncode\"\n",
            "3530363536313732",
            234202,
        ),
        (
            "SecDefaultAction \"phase:1,pass,t:lowercase\"\n",
            "70656172",
            234203,
        ),
        // Defaults are retained, and each repeated explicit action remains
        // meaningful; the plan is not deduplicated by transformation name.
        (
            "SecDefaultAction \"phase:1,pass,t:hexEncode\"\n",
            "33353330333633353336333133373332",
            234205,
        ),
    ];
    for (default, expected, id) in cases {
        let explicit = if id == 234205 {
            "t:hexEncode,t:hexEncode"
        } else {
            "t:hexEncode"
        };
        let rules = Engine.load(&format!(
            "SecRuleEngine On\n{default}SecRule REQUEST_HEADERS:X-Fruit \"@streq {expected}\" \"id:{id},phase:1,deny,status:403,{explicit}\"\n"
        )).unwrap();
        let headers = [Header {
            name: b"X-Fruit",
            value: b"Pear",
        }];
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny {
                status: 403,
                rule_id: id
            }
        );
        let miss = [Header {
            name: b"X-Fruit",
            value: b"Plum",
        }];
        let mut tx = rules.transaction(Request::new("GET").with_headers(&miss));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    }

    // t:none clears inherited transforms at its declaration position; a
    // subsequent explicit hexEncode therefore runs exactly once.
    let rules = Engine.load("SecRuleEngine On\nSecDefaultAction \"phase:1,pass,t:hexEncode\"\nSecRule REQUEST_HEADERS:X-Fruit \"@streq 50656172\" \"id:234204,phase:1,deny,status:403,t:none,t:hexEncode\"\n").unwrap();
    let headers = [Header {
        name: b"X-Fruit",
        value: b"Pear",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 234204
        }
    );
}

#[test]
fn trim_family_matches_c_locale_ascii_whitespace_without_touching_interior_bytes() {
    type TrimCase = (&'static str, &'static [u8], &'static [u8], &'static [u8]);
    let cases: [TrimCase; 3] = [
        ("trim", b"\x0b pear\t\x0b", b"pear", b"plum"),
        ("trimLeft", b"\x0b pear\t\x0b", b"pear\t\x0b", b"plum"),
        ("trimRight", b"\x0b pear\t\x0b", b"\x0b pear", b"plum"),
    ];
    for (offset, (name, input, expected, miss)) in cases.into_iter().enumerate() {
        let id = 234100 + offset as u64;
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq {}\" \"id:{id},phase:1,deny,status:403,t:{name}\"\n",
                String::from_utf8_lossy(expected)
            ))
            .unwrap();
        let mut matching = rules.transaction(Request::with_uri(input, b"/"));
        assert_eq!(
            matching.process_request_headers().unwrap(),
            Outcome::Deny {
                status: 403,
                rule_id: id
            }
        );
        let mut nonmatching = rules.transaction(Request::with_uri(miss, b"/"));
        assert_eq!(
            nonmatching.process_request_headers().unwrap(),
            Outcome::Continue
        );
        let mut isolated = rules.transaction(Request::with_uri(input, b"/"));
        assert_eq!(
            isolated.process_request_headers().unwrap(),
            Outcome::Deny {
                status: 403,
                rule_id: id
            }
        );
    }
}

#[test]
fn url_encode_public_rule_matches_published_fruit_label_reproducer() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit-Label \"@streq a%2db%2ec%5fd\" \"id:234001,phase:1,deny,status:403,t:urlEncode\"\n")
        .unwrap();
    let run_header = |value: &[u8]| {
        let headers = [Header {
            name: b"X-Fruit-Label",
            value,
        }];
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        tx.process_request_headers().unwrap()
    };
    assert_eq!(
        run_header(b"a-b.c_d"),
        Outcome::Deny {
            status: 403,
            rule_id: 234001
        }
    );
    assert_eq!(run_header(b"fruit-miss"), Outcome::Continue);

    for (id, value, expected) in [
        (234010, b"-".as_slice(), "@streq %2d"),
        (234017, b".".as_slice(), "@streq %2e"),
        (234018, b"_".as_slice(), "@streq %5f"),
        (234011, b"".as_slice(), "@rx ^$"),
        (234012, b"fruit".as_slice(), "@streq fruit"),
        (234013, b"a b".as_slice(), "@streq a+b"),
        (234014, &[0xff][..], "@streq %ff"),
        (234015, b"a-b.c_d".as_slice(), "@streq a%2db%2ec%5fd"),
    ] {
        let rules = Engine
            .load(&format!(
                r#"SecRuleEngine On
SecRule REQUEST_HEADERS:X-Fruit-Label "{expected}" "id:{id},phase:1,deny,t:urlEncode"
"#
            ))
            .unwrap();
        let headers = [Header {
            name: b"X-Fruit-Label",
            value,
        }];
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny {
                status: 403,
                rule_id: id
            }
        );
    }
    let composed = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit-Label \"@streq a%2db%2ec%5fd\" \"id:234016,phase:1,deny,t:urlEncode,t:lowercase\"\n")
        .unwrap();
    let headers = [Header {
        name: b"X-Fruit-Label",
        value: b"A-B.C_D",
    }];
    let mut tx = composed.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 234016
        }
    );
    assert!(Engine.load("SecRule REQUEST_METHOD \"@streq GET\" \"id:234002,phase:1,deny,t:notARealTransform\"\n").is_err());
}

#[test]
fn ordinary_rules_execute_new_transformations_and_preserve_order_and_reset() {
    assert_eq!(
        run(
            "SecRule REQUEST_METHOD \"@streq 900150983cd24fb0d6963f7d28e17f72\" \"id:93319,phase:1,deny,status:403,t:md5,t:hexEncode\"",
            b"abc"
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 93319
        }
    );
    for (id, transformation) in [
        (93320, "parityEven7bit,t:parityZero7bit"),
        (93321, "parityOdd7bit,t:parityZero7bit"),
        (93322, "parityZero7bit"),
        (93324, "parityEven7bit,t:parityEven7bit,t:parityZero7bit"),
    ] {
        assert_eq!(
            run(
                &format!(
                    "SecRule REQUEST_METHOD \"@streq FUJI\" \"id:{id},phase:1,deny,status:403,t:{transformation}\""
                ),
                b"FUJI"
            ),
            Outcome::Deny {
                status: 403,
                rule_id: id
            }
        );
    }
    assert_eq!(
        run(
            "SecRule REQUEST_METHOD \"@rx ^$\" \"id:93325,phase:1,deny,status:403,t:parityOdd7bit\"",
            b""
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 93325
        }
    );
    assert_eq!(
        run(
            "SecRule REQUEST_METHOD \"@streq FUJI\" \"id:93323,phase:1,deny,status:403,t:uppercase,t:none\"",
            b"FUJI"
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 93323
        }
    );
    assert_eq!(
        run(
            "SecRule REQUEST_METHOD \"@streq FUJI\" \"id:93302,phase:1,deny,status:403,t:uppercase\"",
            b"fuji"
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 93302
        }
    );
    assert_eq!(
        run(
            "SecRule REQUEST_METHOD \"@streq pear\t \" \"id:93303,phase:1,deny,status:403,t:trimLeft\"",
            b" \tpear\t "
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 93303
        }
    );
    assert_eq!(
        run(
            "SecRule REQUEST_METHOD \"@streq  \tpear\" \"id:93304,phase:1,deny,status:403,t:trimRight\"",
            b" \tpear\t "
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 93304
        }
    );
    assert_eq!(
        run(
            "SecRule REQUEST_METHOD \"@streq a  b\" \"id:93305,phase:1,deny,status:403,t:replaceNulls\"",
            b"a\0\0b"
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 93305
        }
    );
    assert_eq!(
        run(
            "SecRule REQUEST_METHOD \"@streq fuji\" \"id:93306,phase:1,deny,status:403,t:uppercase,t:none\"",
            b"fuji"
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 93306
        }
    );
    assert!(Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq x\" \"id:93307,phase:1,pass,t:notARealTransform\"\n").is_err());
}

#[test]
fn sql_hex_decode_runs_through_public_fruit_label_rule() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit-Label \"@streq Fruit: apple\" \"id:93330,phase:1,deny,status:403,t:sqlHexDecode\"\n")
        .unwrap();
    let run_label = |value: &[u8]| {
        let headers = [Header {
            name: b"X-Fruit-Label",
            value,
        }];
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        tx.process_request_headers().unwrap()
    };
    assert_eq!(
        run_label(b"Fruit: 0x6170706c65"),
        Outcome::Deny {
            status: 403,
            rule_id: 93330
        }
    );
    assert_eq!(run_label(b"Fruit: pear"), Outcome::Continue);
    assert_eq!(run_label(b""), Outcome::Continue);
}

#[test]
fn phase_default_transformations_execute_and_rule_none_resets_them() {
    let run_source = |source: &str| {
        let rules = Engine.load(source).unwrap();
        let headers = [Header {
            name: b"X-Fruit-Label",
            value: b"APPLE",
        }];
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        tx.process_request_headers().unwrap()
    };
    let source = "SecRuleEngine On\nSecDefaultAction \"phase:1,pass,t:lowercase\"\nSecRule REQUEST_HEADERS:X-Fruit-Label \"@streq apple\" \"id:93340,phase:1,deny,status:403\"\n";
    assert_eq!(
        run_source(source),
        Outcome::Deny {
            status: 403,
            rule_id: 93340
        }
    );

    let explicit = "SecRuleEngine On\nSecDefaultAction \"phase:1,pass\"\nSecRule REQUEST_HEADERS:X-Fruit-Label \"@streq apple\" \"id:93341,phase:1,deny,status:403,t:lowercase\"\n";
    assert_eq!(
        run_source(explicit),
        Outcome::Deny {
            status: 403,
            rule_id: 93341
        }
    );

    let reset = "SecRuleEngine On\nSecDefaultAction \"phase:1,pass,t:lowercase\"\nSecRule REQUEST_HEADERS:X-Fruit-Label \"@streq APPLE\" \"id:93342,phase:1,deny,status:403,t:none\"\n";
    assert_eq!(
        run_source(reset),
        Outcome::Deny {
            status: 403,
            rule_id: 93342
        }
    );

    let reset_then_own = "SecRuleEngine On\nSecDefaultAction \"phase:1,pass,t:lowercase\"\nSecRule REQUEST_HEADERS:X-Fruit-Label \"@streq apple\" \"id:93343,phase:1,deny,status:403,t:none,t:lowercase\"\n";
    assert_eq!(
        run_source(reset_then_own),
        Outcome::Deny {
            status: 403,
            rule_id: 93343
        }
    );
    let error = Engine
        .load("SecRuleEngine On\nSecDefaultAction \"phase:1,pass,t:notARealTransform\"\n")
        .expect_err("unknown default transformations must be rejected");
    assert!(error.to_string().contains("notARealTransform"));
}

#[test]
fn hex_decode_fruit_pairs_add_digits_before_byte_truncation() {
    let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit \"@rx ^.*$\" \"id:247601,phase:1,pass,log,msg:'fruit pair',t:none,t:hexDecode,t:hexEncode,logdata:'%{MATCHED_VAR}'\"\n").unwrap();
    let cases = [
        ("apple", "b9a5"),
        ("pear", "9ebb"),
        ("plum", "a5f6"),
        ("guava", "1ebf"),
        ("APPLE", "b9a5"),
        ("PEAR", "9ebb"),
        ("PLUM", "a5f6"),
        ("GUAVA", "1ebf"),
        ("6170706c65", "6170706c65"),
        ("6170706C65", "6170706c65"),
        ("6170706c65f", "6170706c65"),
        ("4x", "61"),
        ("", ""),
        ("a", ""),
    ];
    let mut observed = Vec::new();
    for (label, _) in cases {
        let headers = [Header {
            name: b"X-Fruit",
            value: label.as_bytes(),
        }];
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 1);
        let message = &tx.messages()[0];
        assert_eq!(message.rule_id, 247601);
        assert_eq!(message.message.as_deref(), Some("fruit pair"));
        let actual = message.logdata.as_deref().unwrap();
        println!("CASE\t{label}\tContinue\t1\t247601\tfruit pair\t{actual}");
        observed.push(actual.to_owned());
    }
    for ((label, expected), actual) in cases.iter().zip(observed) {
        assert_eq!(actual, *expected, "fruit label: {label}");
    }
    // The transform change must not relax rule-loading errors.
    assert!(Engine.load("SecRule REQUEST_HEADERS:X-Fruit \"@rx .*\" \"id:247602,phase:1,pass,t:hexDecodeMissing\"\n").is_err());
}
