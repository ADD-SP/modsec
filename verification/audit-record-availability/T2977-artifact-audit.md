# T-2977 artifact audit: selected F and H source metadata

## Scope and provenance

Artifact `28d31e17-c95e-4950-ba49-02b23501fafc` (SHA-256 `148e013ad5accaeddb5338fd855546af7fc8bf06cc7715e6971ec15cc7a4c545`) is an author-generated paired report for baseline `8dc3adb58cf80f21294495814787e83016c6e4a9`. It was supplied and inspected as a job input without modifying captured files. A second supplied artifact, `5bcac31c-3ff0-4ddc-acda-58d94290f573`, contains additional raw pairs. This is implementer inspection, not independent verification or gap closure.

## Calls and conditions

For the first artifact, native C++ uses `rules.load(source.c_str(), "fresh.conf")`; Rust builds the same SecLang configuration string and calls `Engine.load(&conf)`. Both select `ABFHZ`, use separate private temporary Serial destinations, run ordered GET/PATCH/GET transactions, attach response status 200/419 and `Content-Length: 0`, pass response protocol HTTP/2, then log. The middle request matches ID 98231 and is denied with status 419; both surrounding GETs are non-intervened with status 200. This is one ordered three-transaction group, not three independent cases.

## F raw section result

Direct inspection of `t2938-fresh.LxIG3U/native-record.raw` and `rust-record.raw` resolves the contradictory `REPORT.txt`: for the denied PATCH, native raw lines 19–21 are `---QuZuuCZJ---F--`, `HTTP/1.1 419`, `Content-Length: 0`; Rust raw lines 19–21 are `---audit2---F--`, `HTTP/1.1 419`, `Content-Length: 0`. Both follow the second transaction A section and precede H. Both raw H messages on line 24 associate ID `98231` and `fresh pear`. The first and final GET also have F with status 200 on both sides (native lines 6–8 and 33–35; Rust lines 6–8 and 33–35). Therefore the successful raw capture does not reproduce F omission; the report prose claiming omission and its byte counts are contradicted by the actual captured section.

In the second artifact, direct raw inspection confirms selected F and matching denied status / `Content-Length: 0` on both native and Rust sides for four additional ordered control groups: IDs/statuses 98311/418, 98312/429, 98315/416 and 98316/415. This supports only these recorded groups and does not establish general F compatibility. No F production change is warranted from these captures.

## H source provenance and parity

The first artifact's native C++ call explicitly supplies `fresh.conf` to `rules.load`; the Rust host call is `Engine.load(&conf)`, which carries no source path. The rule text is the same, including `SecRule REQUEST_METHOD "@streq PATCH" "id:98231,phase:1,deny,status:419,msg:'fresh pear'"`, but source-location host inputs differ. Raw line 24 records native `[file "fresh.conf"] [line "6"] [id "98231"]` and Rust `[file ""] [line "0"] [id "98231"]`. This is not an equivalent source-provenance host call, and does not show a general H serializer defect.

`Engine::load_with_source(source, path)` is the in-memory API that supplies caller source path and line provenance. Regression `section_h::h_source_provenance_tracks_host_load_path_and_physical_rule_line` uses the exact rule ID, action, and physical line layout, asserts `fresh.conf`/line 6 with `load_with_source`, then asserts empty/0 with originless `load`. Both perform phase-1 denial and supply response facts before logging. It establishes Rust API semantics in this case, not a fresh native paired run.

## Controls, commands, and limitations

Existing `intervened` tests cover missing selected response facts (`MissingSectionFacts(F)`), host-supplied facts, selection (`ABFHZ` versus `AZ`), and transaction isolation. `phase1` includes the §2.1 GET/POST/GET regression. Targeted commands at the changed test source checkpoint `f87c29afaf54a1113f6ea1fb46aa2b4ed4c4101a`:

* `CARGO_NET_OFFLINE=true cargo test -p modsec --test audit_harness h_source_provenance_tracks_host_load_path_and_physical_rule_line --locked` — 1 passed.
* `CARGO_NET_OFFLINE=true cargo test -p modsec --test audit_harness --locked` — 89 passed.
* `CARGO_NET_OFFLINE=true cargo test -p modsec --test phase1 --locked` — 131 passed, including §2.1.
* `CARGO_NET_OFFLINE=true cargo clippy -p modsec --tests --locked -- -D warnings` — passed.
* `cargo +nightly fmt --all -- --check` — passed.

The commands used the changed test source copied into a preheated isolated container checked out at `d30ab318eb09b3ea2f3163b65c824b72dd04892a`; Cargo used locked offline dependencies. A `clean=true` container could not resolve the pre-existing `json-event-parser` dependency because it had no cached crates.io index/package; the same locked test command passed in the preheated isolated container. A mistyped target `phase1_intervention` was first tried and did not run; the extant `phase1` target then passed. No production change, broad audit compatibility claim, or Gap closure is made. `REG-ACTUAL-AUDIT-RECORD-004` remains open for broader independent assessment.
