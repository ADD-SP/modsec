# RULE-SEVERITY-UPDATE-001: explicit rule severity outranks action updates

- **Category/status:** semantic difference; fix and independent native confirmation recorded; awaiting merge-level closure.
- **Affected scope:** `SecRuleUpdateActionById` severity metadata when the target rule explicitly declares `severity`.
- **Discovery revision:** `6cb93bc2b92d7db8ba13b0858a6b418d4b541924` (PR #320).
- **Exact discriminating fixture (native probe #7721723555):**
  ```apache
  SecRuleEngine On
  SecRule REQUEST_METHOD "@streq GET" "id:42310,phase:1,pass,tag:'orchard',severity:4,msg:'apple'"
  SecRule REQUEST_METHOD "@streq GET" "id:42311,phase:1,pass,msg:'pear',severity:4"
  SecRuleUpdateActionById 42310 "severity:WARNING"
  SecRuleUpdateActionById 42310 "msg:'plum',severity:4"
  SecRuleUpdateActionById 42310 "severity:CRITICAL"
  SecRuleUpdateActionById 42399 "severity:CRITICAL"
  ```
  On matching GET: native `load=2`, two messages (`apple`, severity 4, one tag; `pear`, severity 4, no tags); Rust on the defective revision produced `apple`, `Critical`, orchard, then unchanged pear severity 4. Fixed Rust regression retains apple/severity 4/orchard and pear/severity 4.
- **Evidence:** public native v3.0.17 probe sequence #7721723555 modifies #7721712636. The original public counterexample updates a rule whose original severity is numeric 4; native returns severity 4 while Rust returned `Critical` (severity 2). Designer's native variant run additionally found explicit 0, 4 and 7 retain their original values for updates before or after the rule, including repeated updates. For rules without explicit severity, the baseline is 0; one `CRITICAL` update yields 2, repeated `WARNING/NOTICE/CRITICAL` yields 2, and reversed `CRITICAL/NOTICE/WARNING` yields 4. Thus updates remain effective when severity is omitted, and placement alone does not explain precedence. Original apple message and orchard tag remain; updates still change omitted message metadata, while adjacent pear and missing-ID controls behave as described in the probe report.
- **Reproducible public evidence:** `evidence/severity-update-native/` contains the C++ sources (`probe.cpp`, `boundary.cpp`, `correction.cpp`), invocation scripts, environment capture, and complete raw stdout (`results.txt`, `boundary-results.txt`, `correction-results.txt`). These are author-side observations, not independent verification. From the repository root in the specified ModSecurity fixture image, run:
  ```sh
  cd verification/gaps/evidence/severity-update-native
  pkg-config --modversion modsecurity
  g++ -std=c++17 -Wall -Wextra -pedantic probe.cpp $(pkg-config --cflags --libs modsecurity) -o probe
  ./probe > results.txt
  g++ -std=c++17 -Wall -Wextra -pedantic boundary.cpp $(pkg-config --cflags --libs modsecurity) -o boundary
  ./boundary > boundary-results.txt
  g++ -std=c++17 -Wall -Wextra -pedantic correction.cpp $(pkg-config --cflags --libs modsecurity) -o correction
  ./correction > correction-results.txt
  ```
  `environment.txt` records v3.0.17 runtime/package version, compiler, linked library, and official source archive checksum. The probes use synthetic loopback metadata and only public in-memory `Transaction::m_rulesMessages`; audit output is disabled and server callback output discarded. No file/log sinks or external traffic are used. The captured primary transcript includes every exact rule block, load result, phase return, message/severity/tag observation; boundary and correction transcripts provide the corresponding raw expanded cases.
- **Root cause:** compilation applied `SecRuleUpdateActionById` directly to final rule metadata, conflating an explicitly declared severity (including numeric zero) with omitted/default severity; the native result depends on whether the source rule declared severity, not whether the update directive appears before or after it.
- **Repair:** track IDs whose source rule explicitly declares severity. Apply update severity only to rules without such an explicit action. Keep update processing for omitted severity and preserve message updates.
- **Permanent regression:** `crates/modsec/tests/action_update.rs`, tests `explicit_severity_wins_updates_while_message_and_other_metadata_are_preserved` and `updates_still_apply_when_the_rule_omits_severity`, alongside existing order/message/missing-ID controls.
- **Fixed revision:** `a687f8c16e2598a4c6222b0ae443faa440790277`.
- **Reproduction:** `cargo test -p modsec --test action_update --locked` (6 passed after the change).
- **Independent reverification:** Reviewer agent-1296 independently rebuilt and ran all three committed native probes against local unmodified v3.0.17 at PR head `beadb98ba9d2859fb848a8d3135781d22c0d5bc5`; each stdout matched its committed transcript byte-for-byte. The reviewer confirmed the explicit/omitted, placement, repeated-update, message/tag, adjacent-rule, missing-ID and correction observations and ran `cargo test -p modsec --test action_update --locked` (6 passed). Review #6343938284 records limits: the broader matrix contains tag-update cases outside Rust support, and this does not establish chained/default/other update or general engine compatibility. The reviewer requested replacing an erroneous causal placement comment; corrected in this revision. This is independent re-execution of author-supplied probes, not independent probe authorship.
