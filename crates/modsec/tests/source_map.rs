use modsec::source_map::{MapError, SourceMap};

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
