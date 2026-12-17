# T2171 paired BEFORE / AFTER participating designer evidence

Measured by agent-5145; author/team evidence, **not independent** review,
verification or acceptance. See REPORT-before.md for full BEFORE provenance,
268 repeated snapshots (not 268 unique cases), native public API clients,
normalization and coverage limitations. No product files changed.

## Endpoints and reproduction

BEFORE actual task fork: df1f3afd3ce20ed13b8778b11f9c1a025702f2bd.
AFTER author-requested production checkpoint:
a71f7744fe29c9db7d46440d0957e5485141402f.
AFTER source was extracted via `git archive` of that exact commit to a clean
local disposable /tmp/paired2171-after-a71; only the public example client
was added there. All seven `cargo run --locked -p modsec --example probe2171`
commands completed exit 0. No test suite, Clippy, fmt or independent production
build result is claimed. Native endpoint was NOT rerun: measured original
unmodified installed v3.0.17 BEFORE raw records are reused, not attributed to
a new run. Rust client change only adds message_visibility() observation.

Run reproduce-after.sh inside a disposable checkout of the AFTER commit;
extract this source-only bundle to /tmp/paired2171 first. reproduce.sh documents
the original complete paired run, including native compilation from native.cpp.
compare-after.py combines preserved native/BEFORE with new Rust AFTER.
versions-after.txt is a narrow nonsensitive version allowlist.
All files listed in manifest-before.sha256 passed byte hash checks after AFTER.

**Physical continuity limitation:** disposable workspace resets removed the
original physical files across turns, as previously disclosed. This turn restored
verified archive bytes (SHA256
8e5138815105e1c1be71c36e7f8219d76967ec7017513beceeb718bcb6322e47),
not original inodes. Rules and transaction files are byte-identical to BEFORE,
and a single shared physical set at /tmp/paired2171 (symlink to
/root/t2171-designer-evidence/paired2171) was used for AFTER. Consequently this
is a same-bytes comparison, **not a claim of uninterrupted physical-file
continuity across turns**. No native duplicate measurements were made to hide
that limit. Persisted artifacts permit reproduction if future reset recurs.

## Actual observations / assertion results

All 268 per-snapshot assertions passed for unchanged legacy messages(), TX,
finalized H host view, audit decision and selected status versus Rust BEFORE.
TX also equals native in all snapshots. Thus preservation assertions pass;
that is distinct from compatibility, which still has measured differences.

Filtering new message_visibility() by audit_retained gives 36 native-retained
mismatches (and 36 native-callback mismatches), compared with 75 for unfiltered
legacy messages. Audit selection still differs in 6 logging snapshots and
finalized host H differs from native newly emitted H IDs in 24 snapshots.
Native callback and native retained were identical within measured scope;
no claim is made that native channels differ here.

- `log,noauditlog` pear and reconstructed PUT control 984901: new typed policy
  excludes legacy server messages from projected retained output, matching native
  absence. Original pear-f likewise now projects empty, matching native.
- `nolog,auditlog` plum: native callback/retained has the phase1 message and
  repeated phase5 messages; Rust stores none, so visibility iterator cannot
  supply them. This accounts for 24 mismatching snapshots (two fixture sets,
  three audit modes, four snapshots each). RelevantOnly selection remains wrong.
- `noauditlog,log` cherry reverse-order control: native callback/retained DOES
  contain messages, but Rust marks audit_retained=false and the filtered
  projection wrongly removes them. This accounts for 12 snapshots (matrix,
  three modes, four stages). Native RelevantOnly does not emit, despite those
  retained messages; On does emit them. Thus audit relevance and retention are
  distinct; final audit flag alone does not reproduce ordered save-message
  action effects. This is beyond the separately documented missing plum data.
- Positive apple/mango/apricot and negative peach/guava/date/kiwi controls
  retain their measured behavior; unchanged TX counters progress 1/2/3 and
  fresh/no-match controls stay isolated.

`summary-after.json` contains counts; `normalized-combined.json` preserves
per-transaction/per-stage ordered raw semantic records and actual comparisons.
Raw AFTER stdout and build logs are included. The new server_log flag is
recorded literally; it is not presented as a native callback equality guarantee.
No Rust sink dispatch or serialization was measured; native emitted bytes versus
Rust selected host H are deliberately distinguished. No full compatibility,
metadata parity, safety finding, suite result or emitted-byte parity claimed.
No instrumentation, product edits, implementation commits, intervention calls,
traffic, credentials or security testing. All inputs are fixed local ordinary
fruit-label pass/log synthetic examples.

## Latest checkpoint rerun provenance

Latest AFTER measured at author-requested a71f7744fe29c9db7d46440d0957e5485141402f. Seven public Rust client runs completed exit 0; compare-after.py completed exit 0. All 268 preservation assertions passed. Counts and limitations above remain unchanged, including 36 projected retained mismatches. Earlier 9ad5468 endpoint observations are retained as prior-9ad-* and normalized-combined-9ad.json, not conflated with latest runs. Native BEFORE reused unchanged.

Another disposable turn reset removed prior physical fixtures. Restored combined artifact 7e7d9073-5ee9-4743-b3aa-bbeb5f303f02 (SHA256 b2cf72d70a360354874f12ddf000dc8b3fbcd665d14241b67614c626c3ee529f). All manifest-before.sha256 checks passed. No uninterrupted inode continuity is claimed. This is a same-bytes paired comparison using one shared physical fixture set during this rerun. No product changes, test-suite, fmt, Clippy, or independent evidence claimed.
