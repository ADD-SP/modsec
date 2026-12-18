use modsec::{BodyAccess, BodyLimitAction, ConfigSource, Engine, XmlArgsMode};

#[test]
fn omitted_and_explicit_body_settings_are_read_back_as_effective_values() {
    let default = Engine.load("SecRuleEngine On\n").unwrap();
    assert_eq!(default.request_body_policy().access, BodyAccess::On);
    assert_eq!(default.request_body_policy().limit, 13_107_200);
    assert_eq!(default.request_body_policy().no_files_limit, 131_072);
    assert_eq!(default.request_body_policy().declared_limit, None);
    assert_eq!(default.request_body_policy().declared_no_files_limit, None);
    assert_eq!(
        default.request_body_policy().action,
        BodyLimitAction::Unspecified
    );
    assert!(!default.response_body_access());
    assert_eq!(default.response_body_limit(), 524_288);
    assert_eq!(default.request_body_json_depth_limit(), 512);
    assert_eq!(default.xml_args_mode(), XmlArgsMode::Off);

    let explicit = Engine.load("SecRequestBodyAccess Off\nSecRequestBodyLimit 7\nSecRequestBodyNoFilesLimit 3\nSecRequestBodyLimitAction ProcessPartial\nSecResponseBodyAccess On\nSecResponseBodyLimit 9\nSecRequestBodyJsonDepthLimit 4\nSecParseXmlIntoArgs OnlyArgs\n").unwrap();
    assert_eq!(explicit.request_body_policy().access, BodyAccess::Off);
    assert_eq!(explicit.request_body_policy().limit, 7);
    assert_eq!(explicit.request_body_policy().no_files_limit, 3);
    assert_eq!(explicit.request_body_policy().declared_limit, Some(7));
    assert_eq!(
        explicit.request_body_policy().declared_no_files_limit,
        Some(3)
    );
    assert_eq!(
        explicit.request_body_policy().action,
        BodyLimitAction::ProcessPartial
    );
    assert!(explicit.response_body_access());
    assert_eq!(explicit.response_body_limit(), 9);
    assert_eq!(explicit.request_body_json_depth_limit(), 4);
    assert_eq!(explicit.xml_args_mode(), XmlArgsMode::OnlyArgs);
}

#[test]
fn explicit_values_equal_to_defaults_retain_declaration_provenance() {
    let rules = Engine
        .load(concat!(
            "SecRequestBodyLimit 13107200\n",
            "SecRequestBodyNoFilesLimit 131072\n"
        ))
        .unwrap();
    let policy = rules.request_body_policy();
    assert_eq!(policy.limit, 13_107_200);
    assert_eq!(policy.declared_limit, Some(13_107_200));
    assert_eq!(policy.no_files_limit, 131_072);
    assert_eq!(policy.declared_no_files_limit, Some(131_072));
    let mut tx = rules.transaction(modsec::Request::new("POST").with_request_body(b"fruit=pear"));
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    assert_eq!(tx.request_body(), Some(b"fruit=pear".as_slice()));
}

#[test]
fn ordered_sources_last_setting_wins_and_repeated_declarations_are_not_reparsed() {
    let sources = [
        ConfigSource::new(
            "first.conf",
            "SecRequestBodyLimit 10\nSecParseXmlIntoArgs On\n",
        ),
        ConfigSource::new(
            "last.conf",
            "SecRequestBodyLimit 20\nSecParseXmlIntoArgs Off\n",
        ),
    ];
    let rules = Engine.load_sources(&sources).unwrap();
    assert_eq!(rules.request_body_policy().limit, 20);
    assert_eq!(rules.request_body_policy().declared_limit, Some(20));
    assert_eq!(rules.xml_args_mode(), XmlArgsMode::Off);
}

#[test]
fn effective_body_access_setting_drives_downstream_fruit_label_rule() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRequestBodyAccess On\n",
            "SecRule ARGS_POST:fruit \"@streq pear\" \"id:972001,phase:2,pass,tag:fruit-seen\"\n",
        ))
        .unwrap();
    assert_eq!(rules.request_body_policy().access, BodyAccess::On);

    let request = modsec::Request::with_uri(b"POST", b"/submit")
        .with_headers(&[modsec::Header {
            name: b"Content-Type",
            value: b"application/x-www-form-urlencoded",
        }])
        .with_request_body(b"fruit=pear");
    let mut tx = rules.transaction(request);
    assert_eq!(
        tx.process_request_headers().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(
        tx.process_request_body().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].tags, ["fruit-seen"]);
}
