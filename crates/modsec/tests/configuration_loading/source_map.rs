use modsec::source_map::{MapError, SourceMap};
use modsec::{Engine, LoadErrorKind, statement, target_list};

#[test]
fn maps_crlf_and_utf8_positions_by_byte() {
    let src =
        "# CRS fragment: résumé\r\nSecRule REQUEST_METHOD \\\r\n  \"@streq POST\" \"id:1001\"\r\n";
    let map = SourceMap::new(src);
    let pos = map.position(src.find("POST").unwrap()).unwrap();
    assert_eq!((pos.line, pos.column), (3, 11));
    assert_eq!(map.position(src.len()).unwrap().line, 4);
}

#[test]
fn maps_continued_logical_ranges_to_physical_source() {
    // Concrete SecRule shape used in the CRS initialization/configuration files.
    let src =
        "SecRule REQUEST_METHOD \\\n  \"@streq POST\" \"id:1001,phase:1,deny,status:403\"\r\n";
    let map = SourceMap::new(src);
    let logical = map.logical_lines();
    assert_eq!(logical.len(), 1);
    assert_eq!(
        logical[0].text(),
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:1001,phase:1,deny,status:403\""
    );
    let range = logical[0]
        .map_span(
            logical[0].text().find("POST").unwrap()..logical[0].text().find("POST").unwrap() + 4,
            &map,
        )
        .unwrap();
    assert_eq!(&src[range.start.byte..range.end.byte], "POST");
    assert_eq!(range.start.line, 2);
}

#[test]
fn validates_bad_ranges_and_non_utf8_boundaries_and_supports_eof() {
    let src = "# café\r\n";
    let map = SourceMap::new(src);
    assert_eq!(
        map.range(0..src.len() + 1),
        Err(MapError::InvalidRange {
            start: 0,
            end: src.len() + 1,
            len: src.len()
        })
    );
    assert!(matches!(
        map.position(src.find('é').unwrap() + 1),
        Err(MapError::NotCharBoundary { .. })
    ));
    assert_eq!(map.range(src.len()..src.len()).unwrap().end.byte, src.len());
}

#[test]
fn maps_combined_ranges_across_continued_physical_lines() {
    let src = "# ordinary fruit labels\nSecRule REQUEST_METHOD \\\n  \"@streq POST\" \"id:1001,phase:1,pass\"\n";
    let map = SourceMap::new(src);
    let logical = &map.logical_lines()[1];
    assert_eq!(
        logical.text(),
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:1001,phase:1,pass\""
    );
    let start = logical.text().find("REQUEST_METHOD").unwrap();
    let end = logical.text().find("id:1001").unwrap() + "id:1001".len();
    let mapped = logical.map_span(start..end, &map).unwrap();
    assert_eq!(
        &src[mapped.start.byte..mapped.end.byte],
        "REQUEST_METHOD \\
  \"@streq POST\" \"id:1001"
    );
    assert_eq!((mapped.start.line, mapped.end.line), (2, 3));
}

#[test]
fn generated_statement_and_target_parsers_keep_spans_and_typed_failures() {
    let source = "SecRule REQUEST_METHOD \"@streq POST\" \"id:71001,phase:1,pass\"";
    let parsed = statement::parse(source).unwrap();
    assert_eq!(parsed.targets, "REQUEST_METHOD");
    assert_eq!(parsed.span, 0..source.len());
    let targets = target_list::parse(" ARGS:fruit | !REQUEST_HEADERS:X-Label ").unwrap();
    assert_eq!(targets.len(), 2);
    assert_eq!(
        (targets[0].variable, targets[0].selector),
        ("ARGS", Some("fruit"))
    );
    assert_eq!(targets[0].span, 1..11);
    assert!(target_list::parse("ARGS|:fruit").is_err());
    let bare = "SecRule REQUEST_METHOD @streq GET \"id:71003,phase:1,pass,log,msg:'fruit label'\"";
    let parsed = statement::parse(bare).unwrap();
    assert_eq!(parsed.operator, "@streq GET");
    assert_eq!(&bare[parsed.span], bare);
    for malformed in [
        "SecRule REQUEST_METHOD @streq",
        "SecRule REQUEST_METHOD @streq \"id:1,phase:1,pass\"",
        "SecRule REQUEST_METHOD @streq GET trailing \"id:1\"",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:1\" trailing",
    ] {
        assert!(
            statement::parse(malformed).is_err(),
            "accepted {malformed:?}"
        );
    }

    let bad = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:71002,phase:1,unknown\"\n").unwrap_err();
    assert_eq!(bad.kind(), LoadErrorKind::Unsupported);
    let syntax = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\"\n")
        .unwrap_err();
    assert_eq!(syntax.kind(), LoadErrorKind::Syntax);
}
