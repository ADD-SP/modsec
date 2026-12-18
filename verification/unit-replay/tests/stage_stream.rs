use std::io::Write;
use std::process::{Command, Stdio};

fn run(input: &str) -> std::process::Output {
    let binary = std::env::var_os("CARGO_BIN_EXE_modsec-unit-replay")
        .or_else(|| std::env::var_os("CARGO_BIN_EXE_modsec_unit_replay"))
        .expect("Cargo supplies the stage-bridge binary path");
    let mut child = Command::new(binary)
        .arg("--stage")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("stage bridge starts");
    child
        .stdin
        .take()
        .expect("stdin exists")
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().expect("stage bridge exits")
}

fn run_ftw_host(input: &str) -> std::process::Output {
    let binary = std::env::var_os("CARGO_BIN_EXE_modsec-unit-replay")
        .or_else(|| std::env::var_os("CARGO_BIN_EXE_modsec_unit_replay"))
        .expect("Cargo supplies the stage-bridge binary path");
    let mut child = Command::new(binary)
        .args(["--stage", "--ftw-host"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("FTW stage bridge starts");
    child
        .stdin
        .take()
        .expect("stdin exists")
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().expect("FTW stage bridge exits")
}

fn run_file_profile(root: &std::path::Path, input: &str) -> std::process::Output {
    let binary = std::env::var_os("CARGO_BIN_EXE_modsec-unit-replay")
        .or_else(|| std::env::var_os("CARGO_BIN_EXE_modsec_unit_replay"))
        .expect("Cargo supplies the stage-bridge binary path");
    let mut child = Command::new(binary)
        .args(["--stage", "--file-profile"])
        .arg(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("file-profile stage bridge starts");
    child
        .stdin
        .take()
        .expect("stdin exists")
        .write_all(input.as_bytes())
        .unwrap();
    child
        .wait_with_output()
        .expect("file-profile stage bridge exits")
}

#[test]
fn file_profile_stage_loads_geo_database_and_evaluates_real_rules() {
    let root = std::env::temp_dir().join(format!("modsec-profile-kat-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let database = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../crates/modsec/tests/fixtures/geo-city.mmdb");
    let profile = format!(
        "SecRuleEngine On\nSecGeoLookupDb {}\nSecRule REQUEST_HEADERS:X-Address \"@geoLookup\" \"id:73061,phase:1,pass\"\nSecRule GEO:CITY \"@streq Recife\" \"id:73062,phase:1,pass\"\nSecRule REQUEST_HEADERS:X-Private \"!@geoLookup\" \"id:73065,phase:1,pass\"\nSecRule REQUEST_HEADERS:X-Synthetic \"!@detectSQLi\" \"id:73063,phase:1,pass\"\nSecRule REQUEST_HEADERS:X-Synthetic \"!@detectXSS\" \"id:73064,phase:1,pass\"\n",
        database.display()
    );
    std::fs::write(root.join("profile.conf"), profile).unwrap();
    let input = "STAGE\tgeo\t474554\t2f\t485454502f312e31\nHEADER\tgeo\t582d41646472657373\t3230302e3234392e31322e3331\nHEADER\tgeo\t582d50726976617465\t31302e32332e34322e35\nHEADER\tgeo\t582d53796e746865746963\t68656c6c6f\n";
    let output = run_file_profile(&root.join("profile.conf"), input);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("LOAD\tok\t1"), "{stdout}");
    assert!(
        stdout.contains("STAGE\tgeo\tHEADERS\tContinue\t73061,73062,73065,73063,73064"),
        "{stdout}"
    );
    assert!(stdout.contains("SOURCE\t0\t"), "{stdout}");
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn file_profile_stage_reports_invalid_geo_configuration_as_load_failure() {
    let root = std::env::temp_dir().join(format!("modsec-profile-invalid-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(
        root.join("profile.conf"),
        "SecRuleEngine On\nSecGeoLookupDb missing.mmdb\n",
    )
    .unwrap();
    let output = run_file_profile(&root.join("profile.conf"), "STAGE\tno-run\t474554\t2f\t\n");
    assert!(!output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("LOAD\terror\t"), "{stdout}");
    assert!(!stdout.contains("STAGE\tno-run\tHEADERS"), "{stdout}");
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn ftw_host_policy_processes_empty_request_body_when_connector_does() {
    let rules = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:73041,phase:2,pass,log,msg:'empty-body-host'\"\n";
    let hex: String = rules.bytes().map(|byte| format!("{byte:02x}")).collect();
    let input = format!("RULES\t{hex}\nSTAGE\t0\t474554\t2f\t485454502f312e31\n");

    let legacy = run(&input);
    assert!(
        legacy.status.success(),
        "{}",
        String::from_utf8_lossy(&legacy.stdout)
    );
    let legacy = String::from_utf8(legacy.stdout).unwrap();
    assert!(
        !legacy
            .lines()
            .any(|line| line.starts_with("STAGE\t0\tBODY\t"))
    );

    let ftw = run_ftw_host(&input);
    assert!(
        ftw.status.success(),
        "{}",
        String::from_utf8_lossy(&ftw.stdout)
    );
    let ftw = String::from_utf8(ftw.stdout).unwrap();
    assert!(
        ftw.lines()
            .any(|line| line.starts_with("STAGE\t0\tBODY\tContinue\t73041")),
        "{ftw}"
    );
    assert!(
        ftw.lines().any(
            |line| line.starts_with("STAGE\t0\tLOGGING\tContinue\taudit=")
                && line.ends_with("\t73041")
        ),
        "{ftw}"
    );
}

fn run_retained(input: &str) -> std::process::Output {
    let binary = std::env::var_os("CARGO_BIN_EXE_modsec-unit-replay")
        .or_else(|| std::env::var_os("CARGO_BIN_EXE_modsec_unit_replay"))
        .expect("Cargo supplies the stage-bridge binary path");
    let mut child = Command::new(binary)
        .args(["--stage", "--retain-v1"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("stage bridge starts");
    child
        .stdin
        .take()
        .expect("stdin exists")
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().expect("stage bridge exits")
}

#[test]
fn retained_v1_actual_producer_keeps_occurrence_bytes_and_fresh_transactions() {
    let rules = "SecRuleEngine On\nSecRule REQUEST_URI \"@contains /fruit\" \"id:73021,phase:1,pass,msg:'apple-label',tag:'fruit',tag:'fruit'\"\n";
    let hex: String = rules.bytes().map(|byte| format!("{byte:02x}")).collect();
    let input = format!(
        "RULES\t{hex}\nSTAGE\tfirst\t474554\t2f6672756974\t\nSTAGE\tsecond\t474554\t2f6672756974\t\n"
    );
    let output = run_retained(&input);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        stdout.starts_with("MODE\tretained-v1\nLOAD\tok\t1\n"),
        "{stdout}"
    );
    let rows: Vec<_> = stdout
        .lines()
        .filter(|line| line.starts_with("RETAINV1\t"))
        .collect();
    assert_eq!(rows.len(), 2, "{stdout}");
    let a: Vec<_> = rows[0].split('\t').collect();
    let b: Vec<_> = rows[1].split('\t').collect();
    assert_eq!(&a[1..3], &["first", "0"]);
    assert_eq!(&b[1..3], &["second", "0"]);
    assert_eq!(a[4..6], ["73021", "1"]);
    assert_eq!(a[6], "6170706c652d6c6162656c");
    assert_eq!(a[7], "-"); // unavailable logdata
    assert_eq!(a[8], "6672756974,6672756974"); // ordered repeated tags
    assert_ne!(a[3], b[3], "transaction identities must be fresh");
}

fn run_file(root: &std::path::Path) -> std::process::Output {
    let binary = std::env::var_os("CARGO_BIN_EXE_modsec-unit-replay")
        .or_else(|| std::env::var_os("CARGO_BIN_EXE_modsec_unit_replay"))
        .expect("Cargo supplies the stage-bridge binary path");
    Command::new(binary)
        .args(["--stage", "--file-evidence"])
        .arg(root)
        .stdin(Stdio::null())
        .output()
        .expect("stage bridge starts")
}

fn temp_tree() -> std::path::PathBuf {
    let root = std::env::temp_dir().join(format!(
        "modsec-stage-evidence-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&root).unwrap();
    root
}

#[test]
fn file_evidence_tracks_consumed_occurrences_and_byte_identity() {
    let root = temp_tree();
    std::fs::create_dir_all(root.join("one")).unwrap();
    std::fs::create_dir_all(root.join("two")).unwrap();
    std::fs::write(root.join("main.conf"), "Include one/rules.conf\nInclude two/rules.conf\nInclude one/rules.conf\nInclude empty.conf\n").unwrap();
    std::fs::write(root.join("one/rules.conf"), "# apple\n").unwrap();
    std::fs::write(root.join("two/rules.conf"), "# pear\n").unwrap();
    std::fs::write(root.join("empty.conf"), "").unwrap();

    let first = run_file(&root.join("main.conf"));
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stdout)
    );
    let first = String::from_utf8(first.stdout).unwrap();
    let sources: Vec<_> = first
        .lines()
        .filter(|line| line.starts_with("SOURCE\t"))
        .collect();
    assert_eq!(sources.len(), 5, "{first}");
    assert!(
        sources[0].contains(
            "main.conf"
                .bytes()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
                .as_str()
        )
    );
    let identity = |line: &str| line.splitn(3, '\t').skip(2).collect::<Vec<_>>().join("\t");
    assert_ne!(
        identity(sources[1]),
        identity(sources[2]),
        "same basename at distinct paths must remain distinct"
    );
    assert_eq!(
        identity(sources[1]),
        identity(sources[3]),
        "duplicate include occurrence has same identity"
    );
    assert!(sources[4].ends_with("\t0\tcbf29ce484222325"), "{first}");
    assert!(first.contains("LOAD\tok\t1"));

    let repeat = run_file(&root.join("main.conf"));
    assert_eq!(String::from_utf8(repeat.stdout).unwrap(), first);
    std::fs::write(root.join("one/rules.conf"), "# grape\n").unwrap();
    let changed = run_file(&root.join("main.conf"));
    let changed = String::from_utf8(changed.stdout).unwrap();
    let changed_sources: Vec<_> = changed
        .lines()
        .filter(|line| line.starts_with("SOURCE\t"))
        .collect();
    let original_fields: Vec<_> = sources[1].split('\t').collect();
    let changed_fields: Vec<_> = changed_sources[1].split('\t').collect();
    assert_eq!(&original_fields[2..4], &changed_fields[2..4]);
    assert_ne!(
        identity(sources[1]),
        identity(changed_sources[1]),
        "same path/length content change must change byte identity"
    );
    assert_eq!(sources[0], changed_sources[0]);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn missing_include_has_no_successful_or_partial_source_receipt() {
    let root = temp_tree();
    let path = root.join("main.conf");
    std::fs::write(&path, "# apple\nInclude absent.conf\n").unwrap();
    let output = run_file(&path);
    assert!(!output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(!stdout.contains("SOURCE\t"), "{stdout}");
    assert!(stdout.contains("LOAD\terror\t"), "{stdout}");
    assert!(!stdout.contains("LOAD\tok"), "{stdout}");
    std::fs::remove_dir_all(root).unwrap();
}

const RULES_FRAME: &str = "RULES\t53656352756c65456e67696e65204f6e0a53656352756c6520524551554553545f555249202240636f6e7461696e73202f667275697422202269643a37333031312c70686173653a312c70617373220a53656352756c6520524551554553545f484541444552533a582d4c6162656c202240737472657120636f6c6f7222202269643a37333031322c70686173653a312c70617373220a53656352756c6520524551554553545f424f44592022407374726571207065617222202269643a37333031332c70686173653a322c70617373220a\n";

#[test]
fn stage_bridge_known_answers_preserve_stage_results_and_isolation() {
    let positive = format!(
        "{RULES_FRAME}STAGE\tfruit\t474554\t2f66727569743f713d31\t485454502f312e31\nHEADER\tfruit\t582d4c6162656c\t\nHEADER\tfruit\t582d4c6162656c\t636f6c6f72\nBODY\tfruit\t70656172\n"
    );
    let output = run(&positive);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("LOAD\tok\t1"));
    assert!(
        stdout.contains("STAGE\tfruit\tHEADERS\tContinue\t73011,73012"),
        "{stdout}"
    );
    assert!(
        stdout.contains("STAGE\tfruit\tBODY\tContinue\t73011,73012,73013"),
        "{stdout}"
    );

    let cases = [
        (
            "STAGE\tnegative\t474554\t2f766567657461626c65\t\nHEADER\tnegative\t582d4c6162656c\t6672756974\nBODY\tnegative\t6170706c65\n",
            "STAGE\tnegative\tBODY\tContinue\t",
        ),
        (
            "STAGE\tisolated\t474554\t2f706c61696e\t\nHEADER\tisolated\t582d4c6162656c\t636f6c6f72\n",
            "STAGE\tisolated\tHEADERS\tContinue\t73012",
        ),
        (
            "STAGE\tincomplete\t474554\t\t\n",
            "STAGE\tincomplete\tHEADERS\tContinue\t",
        ),
    ];
    for (frame, expected) in cases {
        let output = run(&format!("{RULES_FRAME}{frame}"));
        assert!(output.status.success());
        assert!(String::from_utf8(output.stdout).unwrap().contains(expected));
    }
}

#[test]
fn malformed_and_incomplete_frames_are_terminal_failures_not_partial_success() {
    for bad in [
        "STAGE\tbad\t4z\t2f\t\n",
        "STAGE\tgood\t474554\t2f\t\nHEADER\tgood\t582d58\t4z\n",
        "HEADER\tnone\t582d58\t76\n",
        "STAGE\tgood\t474554\t2f\t\nUNKNOWN\tx\n",
        "STAGE\tgood\t474554\t2f\t\nBODY\tgood\t61\nBODY\tgood\t62\n",
    ] {
        let output = run(&format!("{RULES_FRAME}STAGE\tqueued\t474554\t2f\t\n{bad}"));
        assert!(!output.status.success());
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(
            stdout.contains("FRAME\terror") || stdout.contains("STAGE\tbad\terror"),
            "{stdout}"
        );
        assert!(
            !stdout.contains("STAGE\tqueued\tHEADERS"),
            "partial transaction ran: {stdout}"
        );
    }
    let no_rules = run("STAGE\tx\t474554\t2f\t\n");
    assert!(!no_rules.status.success());
    assert!(
        String::from_utf8(no_rules.stdout)
            .unwrap()
            .contains("rules_frame_missing")
    );
}

#[test]
fn request_body_known_answers_preserve_presence_empty_and_arbitrary_bytes() {
    let rules = "SecRuleEngine On\nSecRule REQUEST_BODY \"@streq 3\" \"id:73201,phase:2,pass\"\n";
    let hex: String = rules.bytes().map(|byte| format!("{byte:02x}")).collect();
    let frames = format!(
        "RULES\t{hex}\nSTAGE\tabsent\t474554\t2f\t\nSTAGE\tempty\t474554\t2f\t\nBODY\tempty\t\nSTAGE\tbinary\t474554\t2f\t\nBODY\tbinary\t003dff\nSTAGE\tmatch\t474554\t2f\t\nBODY\tmatch\t33\n"
    );
    let output = run(&frames);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(!stdout.contains("STAGE\tabsent\tBODY"), "{stdout}");
    assert!(!stdout.contains("STAGE\tempty\tBODY"), "{stdout}");
    assert!(
        stdout.contains("STAGE\tbinary\tBODY\tContinue\t\n"),
        "{stdout}"
    );
    assert!(
        stdout.contains("STAGE\tmatch\tBODY\tContinue\t73201"),
        "{stdout}"
    );
    let absent_empty = run(&format!(
        "RULES\t{hex}\nSTAGE\tx\t474554\t2f\t\nBODY\tx\ta\n"
    ));
    assert!(!absent_empty.status.success());
    assert!(
        String::from_utf8(absent_empty.stdout)
            .unwrap()
            .contains("invalid_hex_length")
    );
}

#[test]
fn response_phase_known_answers_use_status_ordered_headers_and_text_body() {
    let rules = "SecRuleEngine On\nSecResponseBodyAccess On\nSecRule RESPONSE_STATUS \"@streq 201\" \"id:73101,phase:3,pass\"\nSecRule RESPONSE_HEADERS:X-Reply \"@streq yes\" \"id:73102,phase:3,pass\"\nSecRule RESPONSE_BODY \"@streq done\" \"id:73103,phase:4,pass\"\n";
    let hex: String = rules.bytes().map(|byte| format!("{byte:02x}")).collect();
    let frames = format!(
        "RULES\t{hex}\nSTAGE\tresponse\t474554\t2f\t\nRESPONSE_STATUS\tresponse\t201\nRESPONSE_HEADER\tresponse\t582d5265706c79\t\nRESPONSE_HEADER\tresponse\t582d5265706c79\t796573\nRESPONSE_BODY\tresponse\t646f6e65\n"
    );
    let output = run(&frames);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        stdout.contains("STAGE\tresponse\tRESPONSE_HEADERS\tContinue\t73101,73102"),
        "{stdout}"
    );
    assert!(
        stdout.contains("STAGE\tresponse\tRESPONSE_BODY\tContinue\t73101,73102,73103"),
        "{stdout}"
    );

    let negative = run(&format!(
        "RULES\t{hex}\nSTAGE\tnegative\t474554\t2f\t\nRESPONSE_STATUS\tnegative\t200\nRESPONSE_HEADER\tnegative\t582d5265706c79\t6e6f\nRESPONSE_BODY\tnegative\t6e6f\n"
    ));
    assert!(
        negative.status.success(),
        "{}",
        String::from_utf8_lossy(&negative.stdout)
    );
    let stdout = String::from_utf8(negative.stdout).unwrap();
    assert!(
        stdout.contains("STAGE\tnegative\tRESPONSE_HEADERS\tContinue\t\n"),
        "{stdout}"
    );
    assert!(
        stdout.contains("STAGE\tnegative\tRESPONSE_BODY\tContinue\t\n"),
        "{stdout}"
    );
}

#[test]
fn invalid_response_controls_are_terminal_and_missing_controls_do_not_run_response_phase() {
    for frame in [
        "STAGE\tbad\t474554\t2f\t\nRESPONSE_STATUS\tbad\t99\n",
        "STAGE\tbad\t474554\t2f\t\nRESPONSE_HEADER\tbad\t4z\t\n",
        "STAGE\tbad\t474554\t2f\t\nRESPONSE_BODY\tbad\t\n",
    ] {
        let output = run(&format!("{RULES_FRAME}{frame}"));
        assert!(!output.status.success());
        assert!(
            String::from_utf8(output.stdout)
                .unwrap()
                .contains("FRAME\terror")
        );
    }
    let no_response = run(&format!("{RULES_FRAME}STAGE\tmissing\t474554\t2f\t\n"));
    let stdout = String::from_utf8(no_response.stdout).unwrap();
    assert!(!stdout.contains("RESPONSE_HEADERS"), "{stdout}");
    assert!(!stdout.contains("RESPONSE_BODY"), "{stdout}");
}

#[test]
fn logging_phase_runs_public_engine_and_preserves_prior_intervention() {
    let rules = "SecRuleEngine On\nSecAction \"id:73401,phase:5,log,msg:'logging marker',pass\"\nSecRule REQUEST_METHOD \"@streq POST\" \"id:73402,phase:1,deny,status:403\"\n";
    let hex: String = rules.bytes().map(|byte| format!("{byte:02x}")).collect();
    let output = run(&format!(
        "RULES\t{hex}\nSTAGE\tdenied\t504f5354\t2f\t\nSTAGE\tallowed\t474554\t2f\t\n"
    ));
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        stdout.contains("STAGE\tdenied\tHEADERS\tDeny { status: 403, rule_id: 73402 }\t73402"),
        "{stdout}"
    );
    assert!(
        stdout.contains("STAGE\tdenied\tLOGGING\tContinue\taudit=false\t73402,73401"),
        "{stdout}"
    );
    assert!(
        stdout.contains("STAGE\tallowed\tLOGGING\tContinue\taudit=false\t73401"),
        "{stdout}"
    );
    let denied_headers = stdout.find("STAGE\tdenied\tHEADERS").unwrap();
    let denied_logging = stdout.find("STAGE\tdenied\tLOGGING").unwrap();
    let allowed_headers = stdout.find("STAGE\tallowed\tHEADERS").unwrap();
    assert!(
        denied_headers < denied_logging && denied_logging < allowed_headers,
        "{stdout}"
    );
}

#[test]
fn fruit_controls_bind_supplied_protocol_headers_and_phase_five_to_each_stage() {
    // Local synthetic compatibility control only: each stage has different
    // request metadata. The phase-five rule is deliberately the sole source
    // of its message, so observing it before LOGGING would fail this KAT.
    let rules = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_PROTOCOL \"@streq HTTP/1.0\" \"id:73501,phase:1,pass\"\n",
        "SecRule REQUEST_HEADERS:X-Fruit \"@streq apple\" \"id:73502,phase:1,pass\"\n",
        "SecRule REQUEST_HEADERS:X-Fruit \"@streq pear\" \"id:73503,phase:1,pass\"\n",
        "SecAction \"id:73504,phase:5,pass,log,msg:'fruit logging marker'\"\n",
    );
    let hex: String = rules.bytes().map(|byte| format!("{byte:02x}")).collect();
    let run_pair = |protocol: &str, second_value: &str| {
        run(&format!(
            "RULES\t{hex}\n\
             STAGE\tapple\t474554\t2f\t{}\n\
             HEADER\tapple\t582d4672756974\t6170706c65\n\
             HEADER\tapple\t582d4672756974\t\n\
             STAGE\tpear\t474554\t2f\t485454502f312e30\n\
             HEADER\tpear\t582d4672756974\t{second_value}\n",
            protocol
                .bytes()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>()
        ))
    };
    let positive = run_pair("HTTP/1.0", "70656172");
    assert!(
        positive.status.success(),
        "{}",
        String::from_utf8_lossy(&positive.stdout)
    );
    let output = String::from_utf8(positive.stdout).unwrap();
    assert!(
        output.contains("STAGE\tapple\tHEADERS\tContinue\t73501,73502"),
        "{output}"
    );
    assert!(
        output.contains("STAGE\tpear\tHEADERS\tContinue\t73501,73503"),
        "{output}"
    );
    for id in ["apple", "pear"] {
        let headers = output.find(&format!("STAGE\t{id}\tHEADERS")).unwrap();
        let logging = output.find(&format!("STAGE\t{id}\tLOGGING")).unwrap();
        assert!(headers < logging, "{output}");
        assert!(
            output[logging..]
                .lines()
                .next()
                .unwrap()
                .ends_with("73501,73502,73504")
                || output[logging..]
                    .lines()
                    .next()
                    .unwrap()
                    .ends_with("73501,73503,73504"),
            "{output}"
        );
    }

    // Changing only supplied protocol prevents 73501; changing the second
    // observed header value prevents its pear rule. No inferred success.
    let changed_protocol = run_pair("HTTP/1.1", "70656172");
    assert!(changed_protocol.status.success());
    let output = String::from_utf8(changed_protocol.stdout).unwrap();
    assert!(
        output.contains("STAGE\tapple\tHEADERS\tContinue\t73502"),
        "{output}"
    );
    let changed_header = run_pair("HTTP/1.0", "706c756d");
    assert!(changed_header.status.success());
    let output = String::from_utf8(changed_header.stdout).unwrap();
    assert!(
        output.contains("STAGE\tpear\tHEADERS\tContinue\t73501"),
        "{output}"
    );
}

#[test]
fn caller_load_errors_and_early_terminal_outcomes_are_reported_truthfully() {
    let malformed_rules = run("RULES\t00\nSTAGE\tqueued\t474554\t2f\t\n");
    assert!(!malformed_rules.status.success());
    let stdout = String::from_utf8(malformed_rules.stdout).unwrap();
    assert!(
        stdout.contains("LOAD\terror\tline 1: invalid or unsupported directive syntax"),
        "{stdout}"
    );
    assert!(!stdout.contains("STAGE\tqueued\tHEADERS"), "{stdout}");

    let rules = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:73403,phase:1,deny,status:403\"\n";
    let hex: String = rules.bytes().map(|byte| format!("{byte:02x}")).collect();
    let output = run(&format!("RULES\t{hex}\nSTAGE\tterminal\t504f5354\t2f\t\n"));
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        stdout.contains("STAGE\tterminal\tHEADERS\tDeny { status: 403, rule_id: 73403 }\t73403"),
        "{stdout}"
    );
    assert!(
        stdout.contains("STAGE\tterminal\tLOGGING\tContinue\taudit=false\t73403"),
        "{stdout}"
    );
    assert!(!stdout.contains("STAGE\tterminal\tBODY"), "{stdout}");
}

#[test]
fn explicit_file_profile_loads_in_include_order_and_reports_missing_include() {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("modsec-stage-profile-{nonce}"));
    fs::create_dir_all(&root).unwrap();
    let write = |name: &str, contents: &str| fs::write(root.join(name), contents).unwrap();
    write(
        "first.conf",
        "SecRule REQUEST_URI \"@contains pear\" \"id:73021,phase:1,pass,msg:'first-fruit'\"\n",
    );
    write(
        "second.conf",
        "SecRule REQUEST_URI \"@contains pear\" \"id:73022,phase:1,pass,msg:'second-fruit'\"\n",
    );
    write(
        "main.conf",
        "SecRuleEngine On\nInclude first.conf\nInclude second.conf\n",
    );
    let binary = std::env::var_os("CARGO_BIN_EXE_modsec-unit-replay")
        .or_else(|| std::env::var_os("CARGO_BIN_EXE_modsec_unit_replay"))
        .unwrap();
    let input = "STAGE\tfruit\t474554\t2f70656172\t485454502f312e31\n";
    let run_profile = |main: &str| {
        let mut child = Command::new(&binary)
            .args(["--stage", "--file-profile"])
            .arg(root.join(main))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    };
    let output = run_profile("main.conf");
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{stdout} {stderr}");
    assert!(
        stderr.contains(&format!(
            "file_profile\t{}",
            root.join("main.conf").display()
        )),
        "{stderr}"
    );
    assert!(
        stdout.contains("STAGE\tfruit\tHEADERS\tContinue\t73021,73022"),
        "{stdout}"
    );
    assert!(
        stdout.lines().any(|line| line.starts_with("SOURCE\t")),
        "{stdout}"
    );
    assert!(stdout.contains("LOAD\tok\t1"), "{stdout}");
    write(
        "main.conf",
        "SecRuleEngine On\nInclude second.conf\nInclude first.conf\n",
    );
    let output = run_profile("main.conf");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success(), "{stdout}");
    assert!(
        stdout.contains("STAGE\tfruit\tHEADERS\tContinue\t73022,73021"),
        "{stdout}"
    );
    write("main.conf", "SecRuleEngine On\nInclude absent.conf\n");
    let output = run_profile("main.conf");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(!output.status.success());
    assert!(stdout.contains("LOAD\terror"), "{stdout}");
    assert!(stdout.contains("absent.conf"), "{stdout}");
    write("main.conf", "SecRuleEngine On\n");
    let mut child = Command::new(&binary)
        .args(["--stage", "--file-profile"])
        .arg(root.join("main.conf"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"RULES\t\n").unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(!output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("rules_frame_forbidden_in_file_profile")
    );
    fs::remove_dir_all(root).unwrap();
}

#[path = "stage_stream/file_profile_lifecycle.rs"]
mod file_profile_lifecycle;
#[path = "stage_stream/rx_global.rs"]
mod rx_global;
