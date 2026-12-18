# T-2977 artifact audit: selected F and H source metadata

## Scope and provenance

Artifact `28d31e17-c95e-4950-ba49-02b23501fafc` (SHA-256 `148e013ad5accaeddb5338fd855546af7fc8bf06cc7715e6971ec15cc7a4c545`) is an author-generated paired report for baseline `8dc3adb58cf80f21294495814787e83016c6e4a9`. It was supplied as a job input and inspected without modifying its captured files. This report distinguishes what the artifact itself supports from local API checks; it is not an independent fresh native-engine run and does not close `REG-ACTUAL-AUDIT-RECORD-004`.

## Calls and conditions in the paired report

The paired report states identical `SecRuleEngine On`, `SecAuditEngine On`, `SecAuditLogType Serial`, `SecAuditLogParts ABFHZ`, and one rule `SecRule REQUEST_METHOD "@streq PATCH" "id:98231,phase:1,deny,status:419,msg:'fresh pear'"`. It states ordered GET/PATCH/GET requests, response protocol HTTP/2, host-attached status 200/419 and `Content-Length: 0`, followed by logging; each endpoint writes to a separate private temporary Serial path. It reports GET controls as non-intervened and middle PATCH as denied by ID 98231. This is one ordered three-transaction input group, not three independent cases.

## Paired observations and conflict

The artifact's `REPORT.txt` claims native has selected F and Rust omits it for the denied PATCH, while both records contain H and H source metadata differs (`fresh.conf`, line 6 versus empty filename, line 0). Its report also states native record 1074 bytes and Rust 1006 bytes. This directly contradicts the earlier inspection note in this directory, which incorrectly asserted F appeared in both outputs. That erroneous note is superseded; no F correction is justified by that note. The report prose alone does not resolve the raw-record conflict: its claimed normalized/raw files must be checked directly by the independent verifier before attributing a production cause. Preserve both the reported observation and this conflict; do not claim F is disproven or fixed.

## H provenance check

Rust `Engine::load(source)` is explicitly originless; `Engine::load_with_source(source, path)` supplies the caller's source path and line provenance. Thus the artifact's Rust `[file ""] [line "0"]` does not evidence a general H serializer defect when its native side loaded `fresh.conf`. Added regression `section_h::h_source_provenance_tracks_host_load_path_and_physical_rule_line` reproduces the reported rule ID, action and physical rule line with `load_with_source(..., "fresh.conf")`, asserting `[file "fresh.conf"] [line "6"]`, and contrasts the actual source-less API call, asserting empty/zero metadata. It also runs the phase-1 denial and host response-header/logging calls using isolated in-memory transactions. This confirms API semantics for the checked inputs; it does not claim a new native paired run or establish the precise Rust call used in the archived client beyond the recorded output.

## Controls, commands, and limits

Existing `intervened` tests retain controls for absent selected response facts (`MissingSectionFacts(F)`), supplied response facts, selection (`ABFHZ` versus `AZ`), and transaction isolation. `phase1` retains the §2.1 GET/POST/GET isolation regression. Local commands at `d30ab318eb09b3ea2f3163b65c824b72dd04892a`:

* `CARGO_NET_OFFLINE=true cargo test -p modsec --test audit_harness h_source_provenance_tracks_host_load_path_and_physical_rule_line --locked` — 1 passed.
* `CARGO_NET_OFFLINE=true cargo test -p modsec --test audit_harness native_h_retains_message_metadata_uri_identity_and_actual_save_order --locked` — 1 passed.
* `CARGO_NET_OFFLINE=true cargo test -p modsec --test audit_harness intervened --locked` — 2 passed.
* `CARGO_NET_OFFLINE=true cargo test -p modsec --test phase1 --locked` — 131 passed, including §2.1.

The tests and Clippy used the exact changed test source committed at `f87c29afaf54a1113f6ea1fb46aa2b4ed4c4101a`, copied into the preheated isolated test container checked out at `d30ab318eb09b3ea2f3163b65c824b72dd04892a`; Cargo used `--locked` and `CARGO_NET_OFFLINE=true`. A separate `clean=true` container attempted `cargo test -p modsec --test audit_harness --locked` offline, but could not resolve the pre-existing `json-event-parser` dependency because that clean container had no cached crates.io index/package. This is an environment limitation, not a test result; the same locked command passed in the preheated isolated container. These are implementer self-tests, not independent verification. A mistaken target name `phase1_intervention` was first tried and did not run; the extant `phase1` target was then run successfully. No production change or broad audit compatibility claim is made. Gap `REG-ACTUAL-AUDIT-RECORD-004` remains open pending independent assessment of F and the actual paired raw evidence.
