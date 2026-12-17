# T-2125 updated paired author evidence

Participating Engineering Designer measurements, NOT independent review or independent acceptance. Supersedes the lowercase-directive finding in AFTER.md only for the new measured revision.

BEFORE actual task workspace.base: 566fdab901746cb2ff8de91ad4d753f0191ac9a6 (retained measured records). Earlier AFTER: 9e5d7a68381c0e5d5e9a9daa947c7ef05899b64d. New actual disposable source HEAD, programmatically asserted: b082b6a19c1801cd214229895ea14367a5c281d5.

## Preservation

The prior turn's /tmp was absent again. Restored artifact 4b1f820f-461b-4e47-896b-862d9858e658, SHA256 433f1e492055482744c098a297fcf70a977d704270de2d670552b88787a3f518 to the same absolute path. All 23 physical rule files plus inputs.tsv passed their retained SHA256 manifest before measurement. Both clients opened those SAME physical files. Original inode continuity across turns cannot be claimed; exact bytes and paths are preserved. No generated substitute fixtures used. Original BEFORE and earlier AFTER records remain unchanged. Public #1032 comment #7793323449 text is retained; reconstructed ordinary synthetic public Native-format example, not a claim to possess original private files.

## Actual observations

All 46 fresh client runs (23 pairs) exited zero. Both public clients were freshly source-built: installed unmodified C++ pkg-config modsecurity 3.0.17 and Rust --locked against the exact disposable source checkout. Build logs retained separately. No product edits/commits, reference modification/instrumentation, traffic or intervention calls.

`secauditlogformat Native` now ACCEPTS in Rust and reference, both producing TWO Native A/Z records, equal after declared boundary/time normalization. Prior AFTER rejected it in Rust. Explicit Native/native/NATIVE/nAtIvE, duplicate Native and omitted directive likewise accept with two equal normalized records and equal ordered phase message IDs. In the positive apricot transaction phase 1 message 95861 persists, then phase 5 appends 95862; negative mulberry has no messages. Connection and all processing phases complete successfully (reference 1; Rust Ok(Continue)); raw returns retained, not equated as textual strings.

Disabled controls: audit Off yields zero records while positive messages persist; RelevantOnly yields one positive record and no negative record; rule engine Off yields zero records/messages. Explicit/omitted controls agree. Missing/unknown/extra/quoted/unclosed/native-unknown reject on both. JSON/json/native-json remain reference-accepted with actual JSON records but Rust-rejected; json-native remains reference-accepted with Native records but Rust-rejected at unsupported JSON. These four known capability exclusions remain OPEN; passing scoped assertions does not mean universal admission parity.

Reference uses its local configured synthetic physical sink. Rust returns public serialize_audit_serial bytes, explicitly written by the client; Rust creates no automatic sink. No automatic-I/O parity claimed. Equality compares Native physical content after only random boundary and timestamp/offset replacement; transaction IDs, addresses, ports, record order and body contents are retained. Phase/message normalization selects ordered IDs, while full raw messages and returns are retained. It does not prove all message metadata or wording equivalent.

## Reproduce

Restore this source-only bundle under /tmp. In a disposable clean clone of the exact requested source, run:

```
cd /tmp/t2125-evidence
sha256sum -c fixture-manifest.sha256
bash run.sh after-b082 /tmp/t2125-after-current b082b6a19c1801cd214229895ea14367a5c281d5
python3 assertions.py after-b082
```

run.sh asserts source HEAD, compiles native.cpp with C++17 -Wall -Wextra -Werror and pkg-config flags, copies rust.rs only to the disposable example and builds --locked, then executes and normalizes. Compile outputs and allowlisted versions/lock/archive hashes/link target are retained. Runtime whoAmI confirms v3.0.17. The installed reference's bit-level provenance beyond archive/runtime/link checks was not independently established. No full environment collected.

Build: C++ PASS, Rust client PASS. Execution: 46/46 zero exits. Scoped observational assertions: PASS. No product test suite, formatting, Clippy, coverage, dependency admission or safety checks were performed; these are outside this measurement assignment. Native A/Z ordinary Serial only; no claims for general formats, other sections, repeated logging, timing, concurrency or other production capabilities.

Raw ordered records, normalized per-case JSON, runs.json, comparison.txt and commands are under after-b082. Earlier baseline reports retain their historical conclusions, superseded here for this revision only.
