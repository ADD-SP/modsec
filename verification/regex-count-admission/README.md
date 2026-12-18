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

## Completed baseline job and secondary update limitation

Job `job-0000000000004932` completed: request_count, lib, workspace, §2.1 example,
nightly fmt, Clippy and the new paired suite all passed. Raw artifacts are
respectively `d75e9abd-583e-4e56-92f5-a8a623345cb5`,
`fc9d0afe-9de1-4b9c-9852-837f813a9d04`,
`780fe03e-06c0-42a6-bc15-e1b325c45472`,
`d7dfda9b-c1a5-4120-b579-0a53b7f1f307`,
`fca66580-74f0-46da-a4ad-78d0cd01b3ae`,
`b9f5950b-7020-43de-a291-1a256b729881`,
`cfbe531e-0f7a-4c7b-8472-d33deff7f379`.
The overall job is FAILED because the full original appended-selector replay
has 12 count-update differences (other 36 pairs unchanged). Removing the earlier
operator rejection exposes a separate existing ByMsg target-update rejection,
not repaired here. Original input is unchanged, raw minimal evidence is retained
in `exploratory/updated-count.*`, and OPEN
`T2838-COUNT-TARGET-UPDATE-001` records the distinct root cause. Full failure log:
`77297205-4f53-404a-bcf2-7162868639ad`. These 12 are not compatible or silently
excluded from the full report; this PR only repairs standalone count admission.

Integrated-source job `job-0000000000004934` checks source-tree
`15130cfe6926b2e3fc9f81401ff17eb3f6bec89e` (both `aa3592a1...` and published
`a13159fb...` before this ledger-only update), results pending. Integrated clean
locked affected build PASS: `7ab596be-1a78-4971-9451-8e9f6895fe48`; original exact
source archive plus crates/modsec integration patch SHA256
`d79fcab329387d0fdcf2078a628d577f8633c4f9dce84144cf3e0543cf4cbd10`, same
clean container, inherited settings, no new dependency or Safety impact.

### Integrated check completion

Job `job-0000000000004934` is complete on `aa3592a1abcf28be6d585e2615f6201b5ec0f47c`:
request_count **189 passed**, lib **331 passed**, workspace, §2.1 example,
nightly fmt, affected all-target Clippy and new paired suite all PASS.
Raw artifacts in that order:
`a1654b66-f3bb-4fee-86b1-1a7085a57081`,
`04cfa5cc-0e2b-4ac2-a345-2e86bc317ad8`,
`4c8524ad-c9a3-41b9-928d-dc6acbf791a3`,
`ef8790b0-b1bb-41a2-9ef8-9b920ce422bb`,
`e67a375b-4ff4-46d1-97c2-1d8d885c3dc7`,
`631d0dd7-2916-4009-8a4c-11d956b6cbe0`,
`8befbcf5-d033-4018-a678-3ed4e667c1a7`.
Overall FAILED solely for the same 12 existing count-target-update differences;
full failure `3f3e2208-2821-4dd7-9eda-64a7b64333ab`, status
`056c8124-ede9-4cb9-8b2a-d42235e9ce26`. Source/configuration/tests/harness/input
files are unchanged since that checked source; subsequent edits only document
results and preserve exploratory counterexamples. Independent conclusions and
all OPEN gaps remain pending.
