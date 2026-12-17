use modsec::{Engine, Outcome, Request, UploadMetadata};

#[test]
fn public_rules_observe_upload_field_and_client_filename_by_phase_and_transaction() {
    let labels = [UploadMetadata {
        field_name: b"test",
        file_name: b"client.bin",
    }];
    let request = Request::with_uri(b"POST", b"/").with_upload_metadata(&labels);
    let phase_one = Engine
        .load("SecRuleEngine On\nSecRule FILES_NAMES \"@streq test\" \"id:9101,phase:1,deny,status:403\"\n")
        .unwrap();
    let mut first = phase_one.transaction(request);
    assert_eq!(
        first.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 9101
        }
    );
    let count_rule = Engine
        .load("SecRuleEngine On\nSecRule &FILES \"@eq 1\" \"id:9104,phase:1,deny,status:403\"\n")
        .unwrap();
    let mut counted = count_rule.transaction(request);
    assert_eq!(
        counted.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 9104
        }
    );
    let mut absent = phase_one.transaction(Request::with_uri(b"POST", b"/"));
    assert_eq!(absent.process_request_headers().unwrap(), Outcome::Continue);
    let empty: [UploadMetadata<'_>; 0] = [];
    let mut explicitly_empty =
        phase_one.transaction(Request::with_uri(b"POST", b"/").with_upload_metadata(&empty));
    assert_eq!(
        explicitly_empty.process_request_headers().unwrap(),
        Outcome::Continue
    );

    let phase_two = Engine
        .load("SecRuleEngine On\nSecRule FILES:test \"@streq client.bin\" \"id:9102,phase:2,deny,status:403\"\n")
        .unwrap();
    let mut second_phase = phase_two.transaction(request);
    assert_eq!(
        second_phase.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        second_phase.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 9102
        }
    );
    let other_labels = [UploadMetadata {
        field_name: b"test",
        file_name: b"other.bin",
    }];
    let mut isolated =
        phase_two.transaction(Request::with_uri(b"POST", b"/").with_upload_metadata(&other_labels));
    assert_eq!(
        isolated.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(isolated.process_request_body().unwrap(), Outcome::Continue);
}

#[test]
fn files_names_count_supports_absent_and_duplicate_host_metadata() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule &FILES_NAMES \"@eq 2\" \"id:9115,phase:1,deny,status:403\"\n")
        .unwrap();
    let mut absent = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(absent.process_request_headers().unwrap(), Outcome::Continue);

    let duplicate = [
        UploadMetadata {
            field_name: b"upload",
            file_name: b"first.bin",
        },
        UploadMetadata {
            field_name: b"upload",
            file_name: b"second.bin",
        },
    ];
    let mut populated =
        rules.transaction(Request::with_uri(b"GET", b"/").with_upload_metadata(&duplicate));
    assert_eq!(
        populated.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 9115,
        }
    );
}

#[test]
fn public_rules_preserve_duplicate_field_labels_and_count_each_file() {
    let labels = [
        UploadMetadata {
            field_name: b"upload",
            file_name: b"first.bin",
        },
        UploadMetadata {
            field_name: b"upload",
            file_name: &[0xff, b'x'],
        },
    ];
    let request = Request::with_uri(b"POST", b"/").with_upload_metadata(&labels);
    let names = Engine
        .load("SecRuleEngine On\nSecRule FILES_NAMES \"@streq upload\" \"id:9110,phase:1,deny,status:403\"\n")
        .unwrap();
    let mut tx = names.transaction(request);
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 9110
        }
    );

    let filenames = Engine
        .load("SecRuleEngine On\nSecRule FILES:upload \"@streq first.bin\" \"id:9111,phase:2,deny,status:403\"\nSecRule FILES:upload \"@streq first.bin\" \"id:9112,phase:2,deny,status:403\"\n")
        .unwrap();
    let mut tx = filenames.transaction(request);
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 9111
        }
    );

    let counts = Engine
        .load("SecRuleEngine On\nSecRule &FILES \"@eq 2\" \"id:9113,phase:1,deny,status:403\"\n")
        .unwrap();
    let mut tx = counts.transaction(request);
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 9113
        }
    );
}

#[test]
fn public_sec_rule_chain_matches_borrowed_metadata_on_every_member() {
    // Only the starter carries disruptive actions; the terminal rule is a
    // condition, matching the SecRule chain grammar used by chained_rules.
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule FILES_NAMES \"@streq upload\" \"id:9114,phase:1,deny,status:403,chain\"\n",
            "SecRule FILES:upload \"@streq client.bin\" \"msg:synthetic metadata chain\"\n",
        ))
        .unwrap();
    let matching = [UploadMetadata {
        field_name: b"upload",
        file_name: b"client.bin",
    }];
    let mut tx =
        rules.transaction(Request::with_uri(b"POST", b"/").with_upload_metadata(&matching));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 9114
        }
    );

    let nonmatching = [UploadMetadata {
        field_name: b"upload",
        file_name: b"other.bin",
    }];
    let mut tx =
        rules.transaction(Request::with_uri(b"POST", b"/").with_upload_metadata(&nonmatching));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}
