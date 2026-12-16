# T-1456 participating-design measurements (not independent verification)
Task workspace.base: adc08a89e4e5594998403d8fb882e4a18d959da8.
Scratch revision equals that SHA. No repository files changed or production implementation.
Installed unchanged public C++17 libmodsecurity v3.0.17 and Rust public API baseline.

## Reproduction
Extract bundle to /tmp/namecounts with baseline checked out at /workspace.
Run bash /tmp/namecounts/run.sh. Input: /tmp/namecounts/inputs.tsv.
Individual test:
cd /tmp/namecounts; ./native configs/00.conf inputs.tsv
/workspace/target/debug/namecounts-baseline configs/00.conf inputs.tsv
00/01 = GET/POST names count; 02 = combined names count; 03/04 = GET/POST argument count;
05/06/07 = unkeyed name text; 08/09 = direct apple name member.
Both clients read the SAME physical config and input paths, not translated rule text.
Each config is loaded once then five fresh transactions run query/form/both/repeated/empty.
minimal.conf preserves the two-line reduced admission difference.

## Observations
Native accepts every config. Rust rejects 00, 01 and minimal as typed Unsupported
("unsupported count target"); those Rust configs have NO evaluation or retained messages.
Rust accepts 02–09; actual public retained rule ID/msg/logdata records equal between
clients for these inputs, including phase-1 records retained after phase 2 and rereads.
Both clients continue (native phase return 1; Rust Ok(Continue)).
Continue alone was NOT treated as match evidence.

Native count predicates matched:
case | GET_NAMES p1/p2 | POST_NAMES p1/p2 | ARGS_NAMES p1/p2
query | 2/2 | 0/0 | 2/2
form | 0/0 | 0/2 | 0/2
both | 2/2 | 0/2 | 2/4
repeated | 3/3 | 0/3 | 3/6
empty | 0/0 | 0/0 | 0/0

GET/POST argument count controls match corresponding names counts in this fixture.
Repeated apple labels contribute separately (3 source arguments, not 2 unique names).
Text controls, including ARGS_GET_NAMES:apple and ARGS_POST_NAMES:apple, match
@streq apple, not @streq pear (the value) or @streq 2 (the count).
GET text is visible at phases 1 and 2; POST text only at phase 2.
An ordinary matching rule emits one retained record despite repeated matching names.
Direct-member observations were measured separately, NOT inferred from counts.

Source reading (source-excerpts.txt): Rust compile.rs request_count allowlist at 1218
includes ARGS_NAMES/ARGS_GET/ARGS_POST but omits the two names siblings; variables.rs
already resolves both through argument_names of the corresponding source.
Native parser creates ArgsGetNames/ArgsPostNames member/no-member classes; their dictionary
declarations route to m_variableArgsGetNames/m_variableArgsPostNames.
This supports narrow sibling-count admission, not changes to other selection paths.

## Evidence and limitations
results/ contains raw native automatic stderr, public tx.m_rulesMessages and Rust
tx.messages(). No callback or instrumentation added. Native nondeterministic timestamps
and IDs remain unmodified. summary.txt extracts retained p2 records, not a raw-log substitute.
check-results.txt records targeted retained stability and controls checks.
environment.txt records versions/components, archive hash and linked libraries.
Sources, configs, inputs, generated scratch Cargo.lock and commands are preserved.
Initial Rust client compilation failed from wrong Header constructor/lifetime spelling;
corrected client builds successfully. No workspace tests, Clippy, formatting, coverage or
independent verification claimed. Native is research-only. No dependencies changed.
provenance.txt records local source/license/advisory notes, not exhaustive advisory assurance.

Coverage: ordinary counts, repeated-label and empty edges, baseline typed unsupported error.
No custom parsing, ordering, macro behavior, JSON, generated fields or unresolved selectors
modeled from counts. Only synthetic benign offline fruit labels; no external traffic.
Author must add permanent normal/edge/error regressions and bilingual repository docs.
Artifact is design input, not implementation, acceptance or independent conclusion.
