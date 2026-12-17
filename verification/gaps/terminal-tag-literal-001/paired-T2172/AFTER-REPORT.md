# T-2172 participating paired BEFORE / AFTER evidence

Measured by agent-5144, participating Designer: author evidence, NOT independent review or acceptance.

BEFORE: actual task workspace.base df1f3afd3ce20ed13b8778b11f9c1a025702f2bd. See BEFORE-REPORT.md for original measured methods, public comment provenance and limitations. AFTER: exact author-requested production checkpoint 6d3c2eb01b9f1b34061301dab24c71156a869648, asserted in a fresh local disposable clone /tmp/t2172-after-product before adding the preserved public consumer example. No product changes, implementation commits, instrumentation, intervention calls or safety work.

The preserved physical files were restored byte-for-byte from BEFORE archive 89a42114-4b53-42cb-a501-4c645a237d48 (SHA256 6dcfc4f08798c47892ab7ab0a6ac149005171d1171e24d776325dfa67ccd30d0) to the exact original paths. Hash checks before/after succeeded. No fixture regeneration, renamed inputs, duplicate BEFORE measurement or native rerun. Retained original native public-interface measurements are the baseline. Source-built Rust consumer uses tx.messages() and identical eight transactions per file, in file and text load modes. C++ source uses public tx.m_rulesMessages and processURI(uri,method,version), linked through pkg-config modsecurity to unmodified installed 3.0.17.

## Observed results

37 distinct configs (modes/repeats are not extra cases). Native accepts 35. Rust BEFORE accepts 27, AFTER accepts 34. Ordered normalized agreement improves from 29/37 to 36/37 in both file and text mode. Both engines retain file/text consistency. Seven of eight previous discrepancies now agree, including original public new-open-significant-text and new-open-significant-comment. All accepted configuration observations agree exactly in normalized ordered messages/tags and file origins.

**Remaining discrepancy: altered-lf-text**. Last source bytes are `tag:'nectarine3"\nplum` with literal LF, no final newline. Native accepts, final tag is bytes `nectarine3"\nplum` (hex 6e6563746172696e6533220a706c756d), ordered IDs 417231/417232 on HEAD /quince; Rust rejects file and text with line 4 invalid or unsupported directive syntax. Full fixed ordinary synthetic source is fixtures/altered-lf-text.conf. This is a measured remaining compatibility difference, not a failed checker or environment issue. No claim of full task success.

Checker assertions PASS: exact independently derived ordered matching IDs at every applicable phase, transaction misses/repeats, native literal open-suffix bytes, Rust public label/message consistency, file/text consistency. Raw return values are retained separately: native all 1, Rust all Ok(Continue); these distinct raw representations are not asserted equal. Native accepted transactions: 280/mode; Rust AFTER: 272/mode. Raw/normalized files and before-after-summary.json distinguish observations from assertions.

## Reproduction

Extract at /tmp/t2172-pairs. Preserve original fixture paths and contents. Use a clean disposable source checkout of exact AFTER SHA, then:

`PRODUCT=/path/to/disposable-checkout bash /tmp/t2172-pairs/reproduce-after.sh`

This runs Rust only against preserved native records. Both client sources, full original public comment, input materializers, complete original BEFORE reproducer, checker, Cargo.lock, raw records and normalized records are retained. Root Rust raw/normalized observations and comparison.json represent AFTER; before/ retains original Rust BEFORE; native root files are unchanged original BEFORE. after/ separately retains endpoint, logs, raw/normalized records and comparison. Full native rebuild/reproduction is available in reproduce.sh but was not repeated for this AFTER measurement.

Checks tracked separately: locked public-consumer build/run file PASS; locked public-consumer build/run text PASS; comparison checker PASS; physical input hashes PASS. Product tests NOT RUN (author owns tests); Clippy NOT RUN; formatting NOT RUN. No broad suite/startup run. Allowlisted tool versions and flags in versions.txt and after/versions.txt. Same Rust/Cargo 1.100.1, g++ 14.2.0, pkg-config modsecurity 3.0.17. No environment dump or credentials collected. Binary/build artifacts excluded from package.

Scope remains finite local benign ordinary ASCII fruit-label pass/log rules only, no corpus, traffic, security research, arbitrary syntax, independent verification, audit sink, intervention, performance or safety claim.
