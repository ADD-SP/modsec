use modsec::{Engine, Outcome, Request};
use std::collections::BTreeMap;

const ABSENT: &str = "<absent>";

#[test]
fn t1811_native_files_replay_and_match_summary_observations() {
    let root = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../verification/paired/T-1811-native"
    );
    let root = std::path::Path::new(root);
    let inputs_original = std::fs::read_to_string(root.join("inputs-original.txt")).unwrap();
    let inputs_fruit = std::fs::read_to_string(root.join("inputs-fruit.txt")).unwrap();
    let summary = std::fs::read_to_string(root.join("summary.tsv")).unwrap();
    let mut expected = BTreeMap::new();
    for row in summary.lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        assert_eq!(fields.len(), 10, "malformed native summary row: {row}");
        expected.insert(
            (fields[0].to_owned(), fields[1].parse::<usize>().unwrap()),
            fields,
        );
    }

    let original_configs = [
        "repo_independent",
        "repo_standalone",
        "repo_protected_tx",
        "repo_minimal",
    ];
    let fruit_configs: Vec<_> = std::fs::read_to_string(root.join("manifest.txt"))
        .unwrap()
        .lines()
        .chain(
            std::fs::read_to_string(root.join("manifest-supplement.txt"))
                .unwrap()
                .lines(),
        )
        .map(str::to_owned)
        .collect();
    assert_eq!(fruit_configs.len(), 171);
    for label in original_configs
        .iter()
        .map(|name| name.to_string())
        .chain(fruit_configs)
    {
        let input_text = if label.starts_with("repo_") {
            &inputs_original
        } else {
            &inputs_fruit
        };
        let uris: Vec<_> = input_text.lines().collect();
        assert_eq!(uris.len(), 8);
        let source =
            std::fs::read_to_string(root.join("rules").join(format!("{label}.conf"))).unwrap();
        let rules = Engine
            .load(&source)
            .unwrap_or_else(|error| panic!("{label}: {error}"));
        for (index, uri) in uris.iter().enumerate() {
            let row = &expected[&(label.clone(), index + 1)];
            assert_eq!(row[2], *uri, "{label} transaction {}", index + 1);
            let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
            assert_eq!(
                tx.process_request_headers().unwrap(),
                Outcome::Continue,
                "{label} transaction {} phase 1",
                index + 1
            );
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);

            let actual_ids = tx
                .messages()
                .iter()
                .map(|message| message.rule_id.to_string())
                .collect::<Vec<_>>()
                .join(",");
            assert_eq!(actual_ids, row[3], "{label} transaction {}", index + 1);
            for (key, field) in [
                ("probe", 4),
                ("chain", 5),
                ("hit", 6),
                ("later", 7),
                ("observed", 8),
                ("readback", 9),
            ] {
                let actual = tx
                    .tx_get(key)
                    .unwrap()
                    .map(|value| String::from_utf8_lossy(value).into_owned())
                    .unwrap_or_else(|| ABSENT.to_owned());
                assert_eq!(actual, row[field], "{label} tx={} TX:{key}", index + 1);
            }
        }
    }
}
