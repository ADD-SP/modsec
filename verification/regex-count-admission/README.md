# Ordinary regex admission on count selectors (T-2838)

## Design and scope

Baseline: `f0f4cdafcf2447e3d4be0454cd8eaad6e0a6c284`. Production/test
checkpoint: `67448a131d21fb960dfb8f6996001227701e7f84`.

A supported count selector resolves a cardinality, serializes it as decimal
bytes, and applies its operator. The collection family does not impose an
additional restriction on ordinary `@rx`. Remove that restriction from the
RequestCount compiler, preserving every other admission arm and unsupported
selector guard. Existing header and TX regex counts are controls, not new
capabilities. Counts remain counts; ordinary value projection is unchanged.

The RequestCount evaluator previously used `regex.is_match`, which ignored
runtime operand expansion and capture. Route it through the existing safe
`match_regex_operand` dispatcher and retain an owned transformed capture subject
for the normal rule/chain capture commit. No borrowed regex ranges outlive their
subject. Negation remains applied once at the condition boundary. No new API,
dependency, lockfile change, rule-ID recognition, instrumentation or external
traffic. T-2816 author confirmed their compile.rs edits affect target-update
helpers/dispatch, not this admission block; no concrete overlap was found.

## Paired evidence and permanent regressions

`inputs/original.conf` is an unchanged copy of the minimized original
`verification/appended-args-semantics/minimal/count-admission.conf`.
The other 30 files cover ARGS/GET/POST values and names, literal and regex member
selectors, request/response headers and names, request scalars, cookies, file
counts, error flags, GLOBAL, RESOURCE, RULE and an existing TX-count control.
Eight inputs cover empty/missing members, repeated names, empty values, mixed
case, decoding and a two-digit count. Each ruleset is reused over independent
transactions in query and form modes. Phase 1 is covered by the original;
variants execute in phase 2. Operator variants include positive/negative regex,
zero/nonzero tests, captures, existing numeric/string controls, plus transformed
and dynamically expanded regex operands. Invalid regex rejection is separate.

At the source checkpoint, **64 file pairs / 496 paired transactions / two
load-rejection pairs, zero scoped differences**. Raw native runtime identity,
load results, phase returns, intervention, callback messages, retained messages,
metadata, native reasons, TX readback and association checks are preserved in
`after/`. The comparator checks successful load, both phase continuations,
absence of intervention, ordered callback/retained msg/logdata streams,
phase/rule association, severity/tags, TX count/last/walk/snap and distinct
transaction identity checks. It does not require identical native reason text,
source offsets or rejection wording. Native reason strings remain in raw files;
audit/persistent storage, disruptive actions, every host API and arbitrary
chains/multiMatch are not claimed covered. These deterministic author fixtures
are not formal random verification or an independent conclusion.

```
OUT=/tmp/t2838-paired bash verification/regex-count-admission/reproduce.sh
python3 verification/regex-count-admission/compare.py /tmp/t2838-paired
cargo test -p modsec --test request_count --locked regex_count_admission
```

`reproduce.sh` uses the locked client dependency graph and inherited Cargo
settings, never replaces RUSTFLAGS. It compiles the ordinary C++ API client
against `/usr/local` v3.0.17 using pkg-config. `provenance.txt` preserves toolchain,
archive hash, linked library hash/components and environment. `/opt` source/CRS
folders have no Git metadata; the failed Git queries are retained, not treated
as version verification. The supplied archive hash and runtime interface verify
the Appendix A reference. Neither reference source nor official inputs were
edited. No diagnostic instrumentation was used.

The integration test replays all 496 transactions and checks native retained
records/metadata, TX readback and Rust phase outcomes. A second test checks
invalid regex rejection and unchanged phrase/global-regex admission guards.
Comparator known-answer controls reject changed logdata, TX association,
phase errors and a spurious accepted invalid pattern. Initial exploration
captured a real missing-count-capture failure; raw results are artifact
`9959fb3b-e2cb-4811-b9f6-2534ee07dbef`. One initial integration run failed a
new fixture's hardcoded severity of -1; native severity is 0. The fixture now
reads actual typed severity and compares it to preserved native output; two
new tests pass. No existing assertion or official expectation was weakened.

## Checks and limitations

- Targeted new tests: 2 passed, 187 filtered at the source checkpoint.
- Clean affected build: PASS in `create_container(clean=true)` (no preheat or
  shared sccache), `cargo build -p modsec --locked --offline --config
  /tmp/t2838-vendor-config.toml`; locked local vendor sources, no network.
  Exact Git archive extracted into empty `/tmp/t2838-clean` (the scratch default
  revision was the baseline, not used). Archive SHA256
  `32add9ac2c8a8dfaeca692b0247449b826026889b551b4dd8f4daa23ba34995c`.
  Full build/environment log artifact `012ac965-6776-4076-95e3-a8a1e07b0cd7`.
- Job `job-0000000000004932`: full request_count/lib/workspace, §2.1 example,
  nightly formatting, affected all-target Clippy and both new/prior paired
  replays are pending, not passed by inheritance.
- Gap `T2794-REGEX-COUNT-ADMISSION-001` stays OPEN pending independent review,
  merged fix and independent verification. No author self-closure.
- Exploratory preexisting TX-count capture difference is separately OPEN in
  `T2838-TX-COUNT-CAPTURE-001`, with minimal raw evidence in `exploratory/`.
  TX regex admission/control without capture is included; TX capture repair is
  not in this bounded PR. `@rxGlobal`/phrase count support and unsupported
  selector families remain unchanged and are not compatibility claims.

## Dependency / unsafe impact inventory

No dependencies changed: §6.2 new-version admission does not trigger. No project
unsafe block/function/impl, ABI, FFI contract, native source, Send/Sync bound or
resource lifecycle changes. The changed safe objects are `compile::compile`
RequestCount operator admission and `evaluate::request_headers` RequestCount
regex dispatch. New paths resolve count bytes, expand operands, call the
existing safe PCRE2 wrapper, retain owned subjects and commit existing TX
capture/action metadata. `regex::{Regex::captures, Regex::with_pattern}` and
`evaluate::match_regex_operand` contain no project unsafe.

Project-owned unsafe exists only in detector.rs and geo.rs. Count detector
operators remain rejected; count GeoLookup admission/execution is unchanged.
No changed/new path calls detector FFI, GEO open/lookup/extract/drop, or changes
the GeoDatabase Send/Sync invariant. Therefore no project-owned unsafe object
is identified as affected. Third-party PCRE2 is still exercised through its
existing safe wrapper, not a new project FFI boundary. Independent review must
confirm this impact assessment; ordinary tests are not Safety proof.

## Publication baseline reconciliation

Actual main advanced to `18cdda9eef2608c349c956f50ba6fffc28e1704b`
(audit parts). Integrated cleanly at
`7e3d1cb6af98d534e313b96c960e8b98f7a08db8`; no count compiler/evaluator
conflicts. Updated the rejected-count-operator diagnostic to mention the newly
supported non-global regex category. New-head checks are required; baseline
job results do not silently substitute for them. Independent review/verification
and both OPEN gaps remain unchanged.
