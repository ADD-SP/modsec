# T-2201 participating Designer BEFORE

This is author-side evidence, not independent verification or approval.
Measured task workspace.base: `7f4af0d951bcc483472c7a8b067d15ef70ee73d9`.
Disposable source clone: `/tmp/t2201-before`; only scratch example client was added.
Product /workspace was read-only. No product edits, instrumentation, safety work,
network transactions, intervention calls, corpus, or security tests were performed.

## Inputs and actual results

`public-comment.md` retains the full public #1040 comment 7797524719 obtained
using read_discussion; all 34 discussion items were read through final page.
Only the public count.conf and its six original new.tsv inputs were reproduced,
not unrelated examples in that comment. AST constant extraction independently
checks exact input bytes against the public body (see verification txt).

Five rulesets reused for ordered independent transactions: original count (6),
pattern/literal/whole/renamed controls (13 each). Both clients open exactly the
same physical configuration and TSV file; no fixture regeneration between them.
Per-execution inode/device/hash records are in before/summary.json and preserved
for AFTER. Query-key percent decoding is one ordinary preparation control.

Original public count.conf: native 7 ordered OBS rows, Rust 2. Native emits
219330 on transactions 0/1/3/4/5; both emit literal 219331 on transactions 3/4.
Unrelated transaction 2 emits neither. This reproduces the cited public residual.

Pattern @ge 0 rules expose both count value and MATCHED_VAR_NAME immediately and
through phase-2 TX.saved readback. On repeated matching key, distinct matching
keys and empty-valued matching pairs, native count=2 but Rust=0. Single and mixed
matching/unrelated keys give native=1, Rust=0. Missing/unrelated count=0 on both.
Encoded ordinary name hamper%5F37 plus hamper%5F82 gives native=2, Rust=0.
The final repeat returns native=2/Rust=0 in fresh transactions, and no-query
control returns 0 on both. Native metadata name is ARGS_GET:regex(^hamper_);
Rust is ARGS_GET:/^hamper_/ (also differs when count values are both zero).
Both produce 26 OBS rows but full ordered stream equality FAILS.

Renamed ordinary /^crate_/ control gives native 2/2/1 for matching repeated,
distinct and single cases, Rust=0. Metadata has the same regex-versus-slashes
difference. Literal and whole collection controls agree on all 26 OBS rows each.

All 10 rule loads and executions completed successfully (exit 0). Assertions:
physical file before/after identity PASS; source/public input identity PASS;
ordered stream comparison 2/5 PASS, three FAIL as retained (not all-pass).

## Observation scope and normalization

Raw stdout includes full Rust tx.messages() Debug and native public
m_rulesMessages m.log() records, input order and stage returns. Native uses
processURI(uri, method, "1.1"), not a method/version parameter permutation.
OBS is a semantic projection of transaction index, stage, rule ID, message and
logdata in emission order. No sorting, deduplication, payload rewriting, or
normalization of variable metadata names. Timestamps, unique IDs and engine prose
from raw Debug/log are not text-equated. Native stage integer 1 and Rust Continue
are retained raw rather than asserted text-equal. No intervention/status was read.
No full audit/error sink, all public metadata, captures, unsupported syntax, POST,
other variable collections, target updates, chain effects or arbitrary regex
coverage is claimed. Match/count effects are observed only via these messages
and later-rule TX readback. Baseline identity and statements are limited to this
measured base, not later PR packaging or moving main.

## Build and environment

Rust consumer: cargo build --locked -p modsec --example t2201_pair with
--manifest-path /tmp/t2201-before/Cargo.toml: PASS (before-build.log).
Native consumer: c++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity):
PASS (native-build.log). No archived executables were used. No production native
link was introduced: C++ is isolated comparison only. Runtime whoAmI(), pkg-config
and recorded library/tar hashes identify installed unmodified v3.0.17.
versions.txt/native-features.txt are nonsensitive allowlists, not full environment.
Dependencies locked by recorded Cargo.lock hash. Cache reuse was allowed; this
is a clean source checkout, not a claim of uncached dependencies.
Product tests/build -Dwarnings/Clippy/formatting: NOT RUN; author owns these checks.
Source-consumer builds and comparison assertions are tracked separately.
See reproduce.sh, generate.py (historical fixture creation only), run.py, sources,
raw outputs, projections, diffs and per-consumer commands in summary.json.

AFTER is not yet measured; exact production-checkpoint request pending.
