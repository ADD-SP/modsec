# Ordinary terminal SecAction message (T-2773)

## Design and scope

Baseline `379b3ee767946ed2289452350cab37f154405961`; production fix and
permanent regressions `18d0b651362982f72d5b9021e946a1c35a98d36d`.
This repairs five independently reported admission/message differences from
T-2765, not an established regression from #1315. The original independent
report is retained under `source/`; its complete archive is artifact
`e7f44cd8-9d6b-4af5-acb8-dd61375a51ac` (hash in the Gap). Both provided
artifacts were initially unavailable, then access was granted and their hashes
were verified during download. No engine conclusion was drawn from access or
client build faults.

The unchanged v3.0.17 scanner permits EOF after an ordinary message without a
closing outer action quote. `inputs/min-open-msg-eof.conf` is the exact original
29-byte example `SecAction "id:276501,msg:plum`, without a final newline.
Native admits one unconditional rule and emits `plum`; baseline Rust rejects.
LF/CRLF belong to that terminal message, including blank terminal lines. Closing
the outer quote restores the ordinary delimiter behavior, excluding line endings.
An unclosed single-quoted message is a related predicate path: an available outer
double quote and physical endings remain message data. Neither case means that
arbitrary incomplete declarations should load successfully.

Use the existing generated PEG action parser to recognize complete prefix
entries and a bounded ordinary open message operand, and use the generated
statement grammar to admit precisely that open-envelope candidate. Source loader
framing establishes physical EOF before lowering the terminal operand. Prefix
entries continue through the real compiler: invalid IDs/phases, unknown actions
and numeric apostrophe boundaries remain errors. The compiler stores the terminal
message as message metadata, without synthesizing executable syntax or reparsing
an interpolated quote. Source stripping removes exactly the available envelope,
not every leading/trailing double quote. Existing numeric free-text validation
runs before message lowering. No public API, runtime scheduler or dependencies
change. PEG was already selected; no new handwritten lexer or parser is added.

The supported ordinary label subset excludes whitespace, macros, escapes,
embedded quotes, colon, comma and control bytes. Physical line endings are
separately preserved by provenance. General multiline predicate ownership,
Include/composed-source parity and wider metadata syntax are held, not passed.
No detector, security probe, external traffic, instrumentation, upstream input
edits, official full-suite claim or random-campaign count is involved.

## Reproduce and observations

From a clean checkout of the desired revision:

```sh
bash verification/open-secaction-message/reproduce.sh /tmp/t2773-pairs
python3 -B verification/open-secaction-message/test_compare.py
cargo test -p modsec --test rule_origin open_secaction_message --locked
cargo test -p modsec --test rule_origin --locked
cargo test -p modsec --test message_logging --locked
cargo test -p modsec --test phase1 --locked
```

The 27 original complete inputs are byte-for-byte from the independent archive,
including numeric tail limits/minimum, apostrophe and overflow errors, closing
quote and phase controls. Baseline author reproduction: **22 agree, 5 differ**;
fix author reproduction: **27 agree, 0 differ**. `evidence/before` and
`evidence/after` preserve native/Rust stdout and stderr, normalization, summaries,
input hashes, runtime version, linked library, compiler versions and Appendix A
archive checksum. These are author observations, not independent closure.
Additional ordinary labels, earlier complete msg/logdata, optional single quote,
outer quote and LF/CRLF variants plus compiler errors are retained under `fresh-*`;
expanded raw evidence is separately indexed, never substituted for originals.
Expanded run: **58 complete inputs, 58 agree, 0 differ**. Complete raw results
are artifact `c2c837a0-403f-41d2-9600-78004dd92c95`, SHA-256
`812b0dd025f9fe1386b95df1d20947352428e692d80fd95d38a702a10ad4c90c`;
`evidence/expanded-summary.txt` is the repository index. This includes the exact
previous diagnostic fixture; accepted-load count in the public Rust client
explicitly includes its ID 71001. The standalone Rust client was then formatted
without semantic changes. 483 release archive source/header/scanner files match
the installed native source bytes; see `evidence/native-source-integrity.json`.

The inherited public clients from T-2765 use unmodified installed v3.0.17 and
Rust Engine/Transaction APIs. Full configuration loads once, followed by fresh
HEAD/GET/HEAD transactions through five phases, stopping at intervention.
Observations include load count, ordered rule IDs/messages, logdata, revision,
version, severity, accuracy, maturity, TX.fruit, phase returns and intervention.
Native callback and retained-message logs remain raw. Normalization decodes native
`\\xNN` diagnostic escaping and Rust string escaping, excludes nondeterministic
native log context (timestamp/unique ID/hostname/source diagnostic wording), and
compares messages per transaction and phase, never merging transaction identities.
None/empty and absent numeric metadata map to native empty/zero. Fixtures have
no tags, redirects or persistent collections; audit is explicitly Off where
configured and no audit-sink coverage is claimed. Reject diagnostics need not
have identical wording. Missing load output or bad phase returns fail the tool;
known-answer/error controls also prove differing message text is not agreement.

## Engineering and safety inventory

No new or upgraded dependencies; Cargo.lock unchanged (§6.2). All production
edits are safe Rust parsing/lowering. Direct affected project-written unsafe/FFI
objects: **none**. Indirect affected project-written unsafe/FFI objects: **none**:
newly admitted declarations schedule existing unconditional pass/log rules, with
owned message strings. They introduce no detector operator, header bridge call,
new byte buffer contract, pointer/length conversion, thread/lifetime contract or
unsafe impl change. Prefix actions use existing validation and execution paths.
Unchanged detector/header wrappers are not reclassified as modified merely by
ordinary message rendering. This is an author impact inventory, not Safety
clearance for unrelated code. If review identifies an affected object, dedicated
Safety and a second reviewer must be routed before merge.

Separate check records/logs accompany delivery: affected tests (including §2.1),
clean-source locked affected build, nightly fmt and all-target affected Clippy
with `-D warnings`. Tests on production-identical documentation/evidence revisions
can reuse earlier results; changed/failed checks must be rerun. No flags are
replaced, target directory deleted or Cargo clean performed. Coverage thresholds
are final-acceptance requirements, not claimed measured here. The Gap remains
open pending independent integrated confirmation.

### Existing assertion corrected using the original native input

The first affected-crate run stopped at an existing assertion in
`ordinary_action_diagnostics::diagnostic_recovery_does_not_admit_malformed_or_change_quoted_commas`:
it required rejection of `SecAction "id:71001,phase:1,pass,log,msg:'fruit"` plus
LF. Pristine native accepts it and records `fruit"` plus LF. The exact original
input is preserved as `original-diagnostic-open-message.conf`; it was added to
the public comparison before changing the assertion. The regression now requires
that actual message instead. Existing quoted-comma, empty-entry, trailing-comma,
numeric, closing-quote and other error assertions are retained, not weakened.
The failed initial run remains archived (job `job-0000000000004790`, artifact
`2c0ec216-7b7f-42d3-b480-d1af99c07357`); its successful fmt/Clippy results are
separate from the failed tests and do not imply an all-pass run. The final full
rerun follows the assertion correction. This is not an upstream input or
expectation edit, nor a harness fault inferred as an engine difference.
