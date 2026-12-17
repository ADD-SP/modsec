# T2237 participating-author BEFORE measurements

Not independent review. No product edits or commits.

## Endpoints and provenance
Rust source: actual task workspace.base `7d86a62ff85ae688d389ff7f2fa8720cda1e6959`.
A clean source export was checked against that revision using a disposable Git
checkout with local object alternates; no tracked diff; only a scratch public
example client was added. The source was compiled with locked dependencies and
`RUSTFLAGS='-D warnings'`. Production library build is included in the example
build, not reported as a separate build command. No tests, Clippy, formatting,
safety, suites, corpus or traffic were executed by this participant.
Native: installed unmodified public ModSecurity v3.0.17, compiled C++17 client
using `pkg-config modsecurity`. `whoAmI()` and pkg-config both confirm 3.0.17.
Official archive SHA256 matches Appendix A. Native was not rebuilt; optional
component inventory is not complete. Allowlisted versions/settings: versions.txt.

Public PR #1059 discussion was read completely (19 items, next_offset null),
including full comment #7799402950. Exact disclosed line reproduced:

```
SecRuleUpdateTargetByMsg fruit-added "ARGS_GET:added"
```

Surrounding synthetic pass/log rules and eight transactions are reconstructed,
not claimed to be the original archived fixtures. Public observation used native
load count12; our reconstructed source has native count5. This difference is
fixture size, not evidence of matching the original complete ruleset.

## Inputs, observations and actual assertions
Both freshly compiled consumers read the same physical 23 configuration files
and same inputs.tsv, eight ordered transactions per accepted configuration.
Shared-byte hashes and physical inode records are retained. Only one reusable
ruleset per config; each transaction is fresh. Native public `processURI(uri,
method,"1.1")`, `m_rulesMessages`; Rust public `Request::with_uri`, `messages()`.
Calls stop at request body/phase2; both empty request body and no headers.
Native connection setup uses fixed local data (no sockets); Rust does not model
connection setup in this client. URI and method witness rules distinguish swapped
public API arguments; wrong-method/URI control removes both witnesses.

Raw native integers and Rust Results are retained separately, never equated.
Normalized records preserve every ordered message, occurrence, rule ID, msg and
expanded logdata including matched metadata and subsequent TX witnesses. Only
setup/API-specific return records and native accepted-count are excluded from
message equality. No normalization of message contents or transaction identities.
Load errors are compared by reject/accept, not wording. Native parser emits some
extra stdout on malformed rules, retained unmodified.

BEFORE: six accepted-on-both controls (single/double quotes, quoted-space label,
ID, quoted-tag, no-update) agree **96/96 ordered phase snapshots** (48 transactions).
Native accepts ten additional configurations rejected by Rust: exact public,
bare target, tabs, berry.note, citrus_7, unmatched and differently cased key,
lower/upper directive spelling and unquoted tag key. Those failed loads are not
transaction passes. Both reject seven invalid variants. All 16 native accepted
configs satisfy explicit expected-message assertions (256 snapshots), as do all
six Rust accepted configs (96 snapshots). See assertions-before.json; assertion
success is distinct from cross-engine compatibility in comparison-before.json.

Native exact-public added-only yields fruit message `ARGS_GET:added=PEAR`, then
later `hits=1;saved=ARGS_GET:added`; original-only yields original metadata;
both yields one retained fruit message and later hits2; miss/absent/FIG/fresh
miss yields no fruit message and hits0/savedempty. No-update and unmatched/case
keys discriminate effectiveness: added-only does not match; original-only does.
Quoted controls on both engines exhibit the same actual behavior. ID and quoted
tag behavior agree; bare tag and directive case remain separately identified
loading differences, not assumptions that this narrow task must change them.

## Reproduction and limitations
Compile/run source only, e.g.:
`bash reproduce.sh /path/to/local/repository 7d86a62ff85ae688d389ff7f2fa8720cda1e6959 before`
Then `python3 assertions.py before`. Script clones a clean local disposable source
checkout and verifies exact HEAD. Never regenerate fixtures for AFTER; use same
physical files and `ONLY_RUST=1 bash reproduce.sh REPO EXACT_CHECKPOINT after`.
Initial Rust client compilation failed due to a missing Transaction lifetime;
corrected source compiled successfully, with the initial error separately saved.
No failed command was relabeled passing. Raw records are screened and contain
only fixed synthetic fruit inputs, IDs, metadata, known source paths, versions
and build commands. No full environment, cache/credential settings or binaries
are packaged. No intervention calls, instrumentation or security testing.

Scope does not cover scalar target execution (T2224), pattern-original metadata
(#1070), mixed capture replay, repeat logging finalization, audit/error sinks,
chains, persistence, arbitrary parsing, or complete compatibility/acceptance.
