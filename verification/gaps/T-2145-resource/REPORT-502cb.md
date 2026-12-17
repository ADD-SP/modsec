# T-2145 paired author evidence: requested retained-value checkpoint

Participating Engineering Designer evidence, NOT independent verification.
Actual task workspace.base BEFORE: 763d7dc245c96f0c47c5d949d7848ad4d4161c1e.
AFTER measured here: 502cb1c04aae2fb4a1b1212e846cbf0e9f781f38.
Historical fa120 records remain unchanged and are NOT this endpoint's evidence.

## Observations and assertion results

Both engines now complete the 11 ordinary configurations and retain matching
value messages. Unbound literal POST: native and Rust both log juice=plum
before/after binding point; phase2 both log juice=plum;peel=apple; fresh GET
both expose plum. Missing RESOURCE colon/dot RHS exposes empty juice on both;
seeded colon/dot exposes pulp=pear;juice=pear. Late nonempty binding hides
unbound values, and later fresh unbound transactions expose them again.
Bound controls remain distinct. These statements concern public messages, not
inferred internal representation.

Strict ordered-message parity plus completion remains **5/23**: four bound
controls and the tracked public reconstruction. **11 ordinary configurations**
complete but differ on RESOURCE count observation: native logs rule954006
(&RESOURCE:juice @eq 1), Rust omits it. All other message snapshots are equal
for these 11 (diagnostic only, NOT compatibility). This remaining observable
count discrepancy must not be hidden by value-message agreement. Ordered
snapshots are cumulative per phase; retained raw output preserves this detail.

Five computed-empty configurations still produce Rust MissingVariable(absent)
then PreviousExecutionFailed while native completes. Separate dynamic-empty
scope; not ordinary-unbound completion failures. Two direct-empty configurations
reject loading on both; matching rejection is not counted as execution parity.
A successful explicit literal-empty native binding was NOT established.
Rust host bind_resource("") returns typed EmptyKey and leaves binding None;
retained host assertion is true. No equivalent typed native host API comparison.

Native raw results repeat historical BEFORE exactly 23/23. Native observation
assertions pass 10/10: these assert actual native values/counts, NOT paired
compatibility. comparison-502cb.json records loading/completion/ordered messages;
combined-observations-502cb.json includes original BEFORE errors and AFTER errors.
Normalization selects ordered record lines and separately keeps load/phase
results; no nondeterministic substitutions. Raw stdout/stderr remain available.

## Provenance and reproduction

Source-only artifact ca58a5bf-6f71-426e-a970-277f0fb9e242 was restored this turn
(SHA256 406574f236f9c2d7adf677a2d1bfb4d2b5ee937cb9aaf7e5879c9121dc3c4b0b).
The previous /tmp physical files did not survive workspace reset. Thus NO
cross-turn inode continuity claim. All preserved fixture/client hashes verify
in physical-check-502cb.txt. Both clients here read the SAME restored physical
rules and inputs. Original public physical fixture is unavailable; public-unbound
is explicitly a tracked reconstruction. Original public comment and provenance
are retained in public-7794122010.txt, README.md and historical reports.

A clean disposable clone of authorized /workspace was detached at the exact
requested SHA; clean status verified before/after. Both clients were freshly
compiled from retained source (not archived executables). Rust uses public
messages(); C++ public m_rulesMessages and processURI(uri,method,version).
Installed unmodified native runtime identifies ModSecurity v3.0.17 (Linux),
pkg-config 3.0.17; versions-502cb.txt records allowlisted tool versions,
native flags and official tarball hash. Ordinary build caches are used; no
uncached-build claim. Product workspace untouched; no implementation commits.

Unpack this directory under /tmp and run:

```
git clone --no-hardlinks /workspace /tmp/t2145-502cb-source
git -C /tmp/t2145-502cb-source checkout --detach 502cb1c04aae2fb4a1b1212e846cbf0e9f781f38
git -C /tmp/t2145-502cb-source rev-parse HEAD
git -C /tmp/t2145-502cb-source status --porcelain
ln -s /tmp/t2145-502cb-source /tmp/t2145-before
(cd /tmp/t2145-pairs && sha256sum -c physical-sha256.txt)
cargo build --locked --manifest-path /tmp/t2145-pairs/Cargo.toml
c++ -std=c++17 /tmp/t2145-pairs/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2145-native
bash /tmp/t2145-pairs/run-502cb.sh
python3 /tmp/t2145-pairs/compare-502cb.py
python3 /tmp/t2145-pairs/combined-502cb.py
```

Use an absent /tmp/t2145-before link; do not alter historical source checkouts.
Retained lockfile fixes external client's dependencies. Ruleset reused across
fresh transactions in input order, separate process per configuration; no
cross-process persistence claim. Comparison covers these finite synthetic fruit
pass/log inputs only, not a general proof. No traffic, sockets, interventions,
instrumentation, security work or real policies. No full audit/error-log claim.

Checks tracked separately on exact AFTER: Rust external-client locked build
PASS (rust-build-502cb.txt); C++ client build PASS (native-build-502cb.txt);
paired execution/normalization completed; native assertions10/10, host assertion
true. No cargo test suite, Clippy, formatting, coverage or Safety claims.
Archive excludes target/builds, executable, source clone and persistent stores.
Only allowlisted text sources, rules, inputs, records, reports, versions and
commands are included; no full environment, caches or credentials.
