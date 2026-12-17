# T-2145 paired author evidence — production checkpoint AFTER

Participating Engineering Designer evidence, NOT independent verification.
BEFORE task fork: `763d7dc245c96f0c47c5d949d7848ad4d4161c1e`.
AFTER production checkpoint: `7fa608cfb4205b94ce035a459ddbf58a606827d4`.
Actual clean disposable clone endpoint and allowlisted versions are in
`versions-after.txt`; exact locked external-client build succeeded (separate
`rust-build-after.txt`). Primary product checkout was not modified. No test
suite, Clippy, formatting or Safety result is claimed by this Designer.

## Findings

* Public tracked reconstruction `public-unbound`: BEFORE InvalidSetVar then
  PreviousExecutionFailed; AFTER all phases complete, ordered public rule
  message snapshots agree with unmodified installed v3.0.17.
* All four bound controls (literal/TX/RESOURCE RHS colon/dot) complete and have
  identical ordered snapshots on AFTER Rust/native.
* Ordinary unbound literal/TX writes now expose `juice=plum`. Seeded RESOURCE
  RHS colon/dot expose `pulp=pear;juice=pear`; missing RESOURCE RHS exposes
  empty juice. Phase2 apple writes, later-phase reads, fresh ordered transaction
  reads, late nonempty fruit-box binding and unbound/bound/unbound switching
  have matching value-log snapshots.
* **Remaining observable discrepancy:** native fires rule954006
  `SecRule &RESOURCE:juice "@eq 1" ... msg:'juice count1'` for an unbound
  written entry, Rust does not. For example in unbound-literal tx0 phase1 both
  log rule954005 `pulp=;juice=plum`, but only native logs rule954006.
  Eleven ordinary cases complete but have this count-message difference:
  late-colon, late-dot, late-literal, late-tx, seeded-colon, seeded-dot, switch,
  unbound-colon, unbound-dot, unbound-literal, unbound-tx. Missing RHS entry is
  present-empty in native (count1), not absent. This is not full compatibility.
* Five computed-empty-key cases retain MissingVariable("absent") then
  PreviousExecutionFailed on Rust, native completes: empty-colon, empty-dot,
  empty-literal, empty-tx, late-empty. Separate dynamic-empty binding scope
  (#1031); not misreported as ordinary unbound behavior or fixed here.
* Two direct-empty variants (`empty-explicit`, `empty-present`) are rejected
  on both engines, not execution passes. No successful explicit literal-empty
  binding comparison is claimed. Host-only public Rust `bind_resource("")`
  still returns typed `ResourceBindingError::EmptyKey`; rule binding remains
  None. Native has no corresponding typed host API comparison.

Strict ordered messages + completion parity is **5/23** fixed configurations;
**2/23** are matching load rejections, **11/23** complete but count-message
mismatches, **5/23** dynamic-empty errors. Native exact raw outputs repeated
identically **23/23** against original BEFORE native outputs. Native observation
assertions **10/10** pass; these are actual-behavior assertions, NOT Rust parity.
`comparison-after.json`, `combined-observations.json`, raw and normalized records
retain these distinctions. Diagnostic equality excluding rule954006 must NOT be
used as a compatibility pass or to discard that observable difference.

## Physical continuity and provenance limitations (supersedes README promises)

The original BEFORE /tmp physical files were lost during disposable workspace
reset(s). They were restored from immutable BEFORE artifact
`69db2d73-93c8-4dd5-935c-dd7ceea82649`, SHA256
`a76a5e946e7b09184064f9995da5df51f741531e9390ab8f4fba7c91a5346b3c`.
`physical-check-after.txt` verifies all preserved rule/input/client hashes.
Literal inode/physical continuity across BEFORE and AFTER cannot be claimed.
AFTER both clients read the identical restored physical .conf and input files;
client source and BEFORE observations are unchanged. No regeneration performed.

Earlier public #1039 #7794122010 retrieval and tracked-fixture reconstruction
limitations remain in README and `public-7794122010.txt`. This is not a replay
of the unavailable original physical public fixture. Retained README is the
historical BEFORE report; this report supersedes its physical-retention promise.

## Reproduction

Unpack source-only artifact under /tmp so directory is /tmp/t2145-pairs.
Freshly clone authorized repository to `/tmp/t2145-after` and check out exact
AFTER SHA above. Confirm `git rev-parse HEAD` equals it and status is empty.
The unchanged external-client Cargo.toml has historical BEFORE path; create
symlink `/tmp/t2145-before -> /tmp/t2145-after` in a fresh scratch environment.
Do not redirect an existing historical checkout or overwrite saved BEFORE data.

```
ln -s /tmp/t2145-after /tmp/t2145-before
cargo build --locked --manifest-path /tmp/t2145-pairs/Cargo.toml
c++ -std=c++17 /tmp/t2145-pairs/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2145-native
bash /tmp/t2145-pairs/run-after.sh
python3 /tmp/t2145-pairs/compare-after.py
python3 /tmp/t2145-pairs/combined.py
(cd /tmp/t2145-pairs && sha256sum -c physical-sha256.txt)
```

Clean SOURCE clone, ordinary build caches allowed, not an uncached build claim.
Native client compiled afresh from source against pkg-config modsecurity3.0.17;
no archived binaries or reference modifications/instrumentation. Public
`tx.m_rulesMessages`, `processURI(uri,method,version)` and Rust `tx.messages()`.
Per-configuration processes reuse one ruleset for ordered independent requests;
no sockets, real policies, credentials, interventions or external traffic.
Only fixed synthetic ordinary fruit pass/log input, no security research.
No audit/error-log/full conformance assertion. Stderr is retained separately.
Connection and per-phase public returns are retained without normalization;
load error classes compared semantically, not wording. Source-only package
excludes target artifacts, cloned source tree, native binary and native stores.
