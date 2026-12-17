# T-2145 paired author measurement at count-lookup production checkpoint

Participating Designer AUTHOR evidence, NOT independent verification.
Measured Rust AFTER: 7c10d603cf90a00fd485e96b94d679f079ca1b85.
Whole tree: 8567c1d71c82c86483e9a66aecabca5a4bfd69e3.
crates/modsec tree: 671cf8231a7b00222acdf4c717972d60652bc91d.
Historical actual task workspace.base BEFORE: 763d7dc245c96f0c47c5d949d7848ad4d4161c1e.
get_task confirms that fork; current moving default/main was not used as origin.

## Actual findings

All 16 ordinary configurations (four bound controls, public reconstruction,
11 unbound/seeded/late/switch configurations) now complete and have identical
ordered cumulative public message snapshots. This includes count witnesses:
no message is dropped or ignored to obtain equality. Strict execution parity
16/23 retained configurations, up from 5/23 at historical 8fbb; other historical
endpoints remain in this combined package. Native exact raw historical repeat
23/23. Observation assertions 10/10 assert native facts, NOT parity.

Ordinary unbound literal/TX writes expose plum immediately, in later phases,
and fresh transactions. Seeded colon/dot reads expose pear. Later binding hides
unbound plum in selected fruit-box; the following unbound transaction sees plum
again. Missing RESOURCE RHS (public reconstruction) completes with empty macro
value, and count1 witnesses agree. Existing bound-value controls still agree.
The prior stateful 502cb value parity now also has matching count observations.

Added two small fixed count-control files, NOT a corpus or suite. Both engines
read the same physical count-controls files and retained input sequence:
POST, GET, PUT, GET. Default-selected shows initial count0 before write,
count1/plum after write, phase2 count1/plum, fresh GET count1/plum, selected
positive bucket PUT count0/empty (no fallback from existing unbound plum), then
next unbound GET count1/plum. Always-bound control likewise agrees on initial
absence, literal write, persistence and counts in its selected bucket. Each
has 92 identical cumulative message rows per engine; both load/complete.
Explicit cross-engine comparison: 2/2; observation assertions:16/16, separately.
These two new files have no historical BEFORE measurement; do not attribute
historical raw records to these files. Total current measured execution parity
18/25, plus two matching load rejections and five outstanding unequal controls.

## Outstanding limits (not compatibility passes)

Five computed-empty binding controls (empty-colon/dot/literal/tx, late-empty)
load both sides; Rust returns typed State(MissingVariable("absent")) then
State(PreviousExecutionFailed), native completes. Separate dynamic binding
scope is still unresolved, not hidden by ordinary parity.
Two direct-empty configurations reject loading on both (empty-explicit,
empty-present). No successful native literal-empty binding established; do not
conflate this with unbound/default storage. Host-only Rust bind_resource("")
returns typed EmptyKey and leaves binding None; assertion true. No C++ host
API equivalence claimed.
Comparison normalizes only ordered cumulative public message snapshots, and
retains load/phase results separately, including all failures. It does not
require equal native rule-count vs Rust success tokens or byte-identical
error prose. No audit/error-log completeness, expiration/deletion, restart,
cross-process persistence, concurrency, intervention or arbitrary selector
claim. No unsafe/Safety, full tests, Clippy, formatting or coverage performed.

## Provenance, environment, checks

Installed unmodified runtime ModSecurity v3.0.17 (Linux), pkg-config 3.0.17;
release archive checksum matches Appendix A. Rebuilt native.cpp from source
with C++17 and pkg-config flags; separately rebuilt Rust source client with
cargo build --locked. Both builds PASS. Default caches reused, no uncached
claim. Tool versions/flags/release hash only in versions-7c10.txt; no environment
dump. Product untouched: clean disposable local source clone at requested
exact commit, no product edits/commits or instrumentation. Public native
m_rulesMessages/processURI(uri,method,version), Rust messages(). No traffic,
credentials, real policies, intervention calls, security research or suites.
Public #1039 discussion reread completely this turn (8 items, next_offset=null),
including full #7794122010; retained public body in public-7794122010.txt.

Restored source-only prior artifact f096d782-85ef-477a-86d3-2192e7570d66,
SHA256 38cf29907294919a726b5bef7f19cdb89397c2ec819420609a587292f3a6e1c8,
under /tmp. Prior physical files did not survive workspace reset: NO cross-turn
inode identity claim. Original public fixture unavailable; public-unbound is
tracked reconstruction, not exact original replay. Retained inputs/rules hash
verify (physical-check-7c10.txt). Both clients in this run use identical shared
physical files, not copied lookalikes; new control hashes recorded separately.
Preserved physical /tmp/t2145-pairs, /tmp/t2145-7c10-source, and native executable
for continuation; durable package excludes executables, target and caches.
Historical actual fork results remain unchanged, not newly rerun or relabeled.

## Reproduce (source-only package unpacked under /tmp)

```
git clone --no-hardlinks /workspace /tmp/t2145-7c10-source
git -C /tmp/t2145-7c10-source checkout --detach 7c10d603cf90a00fd485e96b94d679f079ca1b85
git -C /tmp/t2145-7c10-source rev-parse HEAD HEAD^{tree} HEAD:crates/modsec
git -C /tmp/t2145-7c10-source status --porcelain
# /tmp/t2145-before must be absent before making this link:
ln -s /tmp/t2145-7c10-source /tmp/t2145-before
cd /tmp/t2145-pairs
sha256sum -c physical-sha256.txt
sha256sum -c count-physical-sha256-7c10.txt
cargo build --locked --manifest-path /tmp/t2145-pairs/Cargo.toml
c++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2145-native
bash run-7c10.sh
bash run-count-7c10.sh
python3 compare-7c10.py
python3 combined-7c10.py
python3 compare-count-7c10.py
```

Each engine uses a fresh process per config, reuses its loaded ruleset over
ordered fresh transactions. Native connection/URI returns and both phase
returns, stdout/stderr, typed errors, messages and normalized records retained.
