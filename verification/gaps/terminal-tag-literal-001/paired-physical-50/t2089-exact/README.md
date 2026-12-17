# T-2089 exact-head participating-design follow-up

Measured 2026-12-17, exact PR #1025 head
47be31afbe2b63b7abf1882ad1b09398f0675b4f. Primary checkout remained unchanged.
This is participating-design measurement, NOT independent review/verification.
The author requested this exact-head follow-up. No production changes or trial
patches applied. Rust library freshly source-built in an empty target directory
with locked dependencies and warnings denied; installed unmodified native
v3.0.17 used via a freshly compiled C++ public API client.

## Result

Original public 22 cases: 16 equal, 6 native-accept/Rust-reject.
Expanded 50: 35 equal, 15 native-accept/Rust-reject; native accepts 40, Rust 25.
Every Rust-accepted case has byte-identical ordered retained message projection.
All six assigned cases (bare-cr, min-cr, double-lf, min-double-lf, crlf-blank,
min-crlf-blank) now match native, including exact physical ending bytes.
The original BEFORE source/raw evidence is included under t2089-before:
actual task base 2b5fb9ce193b30f2aede5b42b18be0853830b2ea, original22=10/22,
expanded50=28/50; native40/Rust18 accept. Thus all seven newly accepted expanded
cases match. Native ordered projection is unchanged from BEFORE.

Remaining 15 cases are listed individually in unresolved.json: six original
missing-quote/text configurations; six open EOF suffix variants (CRCR,
tripleLF, tripleCRLF, LFCRLF, CRLFLF, CRLFCR); three closed CR controls
(CR-next, CRCR-EOF, CRCR-next). No claim these share a single cause.
All seven expanded open-following-statement controls reject in both engines.
Accepted closed-following-statement controls retain the following peach rule.
Original single-LF, single-CRLF, padding and closed-next controls still agree.
Raw four-transaction order OPTIONS/GET/OPTIONS/POST is retained for each accepted
configuration. All 960 native and 600 Rust stage returns succeeded. Native
processURI returned 1. No intervention APIs were called.

## Reproduction (source only)

Extract archive at /tmp. All physical rule files are under
/tmp/t2089-before/fixtures; ordered input path is /tmp/t2089-before/manifest.
These are the IDENTICAL files read by both clients. Do not text-normalize them.
Run with a checkout containing the exact source revision:

    git -C /workspace worktree add --detach /tmp/t2089-exact/product 47be31afbe2b63b7abf1882ad1b09398f0675b4f
    cp /tmp/t2089-exact/probe.rs /tmp/t2089-exact/product/crates/modsec/examples/t2089_after.rs
    bash /tmp/t2089-exact/run.sh
    python3 /tmp/t2089-exact/project.py

run.sh records fixture hashes before/after, builds C++ with g++ -std=c++17 and
pkg-config modsecurity flags plus /usr/local/lib runtime path, and runs:

    RUSTFLAGS='-D warnings' CARGO_TARGET_DIR=/tmp/t2089-exact/clean-target cargo run --locked -p modsec --example t2089_after -- /tmp/t2089-before/manifest

Build+execution exits 0 separately for C++ and Rust; projection assertions and
all 50 fixture hashes pass. No tests, Clippy, formatting, coverage or official
suites run/claimed. Versions and permitted build flags are in versions.txt;
Cargo.lock.exact is retained. Native runtime identity in native.err.
Native tarball SHA matches the mission reference. Installed native library
itself was not rebuilt or instrumented here. No binaries/build cache archived.
To reproduce BEFORE instead, use before README/run.sh at its printed base.

## Observation scope and normalization

Full raw outcomes, exact error bytes and phase API returns: native.raw/rust.raw.
Projection removes FILE path, API-specific RETURN/URI_RETURN and exact ERROR
wording only; retains LOAD, transaction index/method, stage, counts, message
order/index, rule ID, message/data and ordered tag bytes (hex). Rejection equality
is admission equality only, not error wording. Native 1 and Rust Ok(Continue)
are successful API conventions, not equated integers. No timestamps/IDs collapsed.
Hex columns are explicit byte projections, not binary clients or patches.
Source generator/exact input strings and full public #1014 comment 7791964909
are retained in before evidence; the comment was also fetched anew with
read_discussion paginated to null in this turn (16964 characters).

Configuration: local SecRuleEngine On, ordinary pass/log labels; synchronous
public APIs; URI /pear, Host pear.invalid, loopback endpoint metadata, empty
bodies, supplied response 200/HTTP/1.1, four independent transactions. See clients
and per-file config for every detail. Native retained tx.m_rulesMessages is
read through modsecurity/rule_message.h; m_rule.m_ruleId, m_message, m_data and
ordered m_tags. processURI order URI, method, version (1.1).
No callbacks/audit destination comparison, intervention/state/captures,
persistence, concurrency, includes/continuations, Unicode, full syntax or broad
compatibility coverage. No network activity, security tests or instrumentation.
No full environment dump. Remaining differences remain open; no gap closure.
