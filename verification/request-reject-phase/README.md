# T2779: explicit request append vs body processing

## Design and measured scope

Baseline: `41cff9b5cf085e21558c2c60fd06121aecac5431`. Production and regression
revision checked: `f12d79d217185ead7ab10242f5bb5e5fc92f596b` (subsequent changes
only add evidence and an executable Rustdoc example). Native: unmodified
ModSecurity v3.0.17; runtime identity in each raw file, archive digest and
allowlisted compiler metadata in `environment.txt`. No instrumentation.

Native append return and intervention are independent: an over-limit Reject
append returns 1, retains none of that chunk, and requests 403 only for Engine
On. Our native harness consumes the intervention at each stage and deliberately
calls body processing afterward. That call returns 1 and runs phase 2 when body
access and the engine are enabled. It is **not** evidence that hosts should ignore
interventions or always continue. Phase-two rule denial is separately observable
(418 in `phase-deny.raw.txt`).

Previously Rust's complete attachment path decided size policy at phase 2 and
returned `RequestBodyRejected` without executing rules. That API is not an
append-call equivalent. Its existing contract is preserved. The additive
`Transaction::submit_request_body` accepts one complete borrowed chunk and
returns independent append success, retention, and intervention status before
rules run. If the host explicitly elects to continue, phase 2 sees the retained
body, not rejected bytes. INBOUND_DATA_ERROR survives independently from
REQBODY_ERROR. A second root cause was exposed by the denial control:
INBOUND_DATA_ERROR expanded correctly in macros but had no direct variable
resolver. It now uses the same transaction-local optional flag, including count
selectors and all evaluator contexts. No fixture-dependent branches.

## Reproduction and observations

Run `bash verification/request-reject-phase/run.sh` from the repository. It
compiles the local native harness with `pkg-config`, generates control configs
from `base.conf` (not official inputs), and runs the grouped Rust tests.
`native.cpp` contains exact ordinary fruit byte chunks and writes a manifest to
`/tmp/t2779-fixtures`. `*.raw.txt` retain unnormalized native results (including
nondeterministic timing and transaction identity) and Rust assertions/results.
To reproduce the denial control append this line to a copy of `base.conf`, then
invoke the same native binary with that config and a manifest output path:

```apache
SecRule INBOUND_DATA_ERROR "@eq 1" "id:82795,phase:2,deny,status:418"
```

Whole `bananaaaa` (9 bytes), limit 8:

| Control | append result | retained | intervention | phase 2 |
| --- | --- | --- | --- | --- |
| On / Reject | 1 | 0 | 403 | empty-body match, TX writes |
| On / ProcessPartial | 0 | 8 | none | TX writes, no empty match |
| DetectionOnly / Reject | 1 | 0 | none | empty-body match, TX writes |
| Off / Reject | 1 | 0 | none | no rules |
| Access Off / Reject | 1 | 0 | 403 | no rules |

Enabled/access-On phase 2 observes inbound=1, processor error=0. Phase 3
messages confirm TX carry-over and those flags; phase 5 confirms TX linkage.
Exact-limit 8 and under-limit controls retain all bytes and have no intervention.
Fresh transactions have no TX leakage. Native split append controls are retained
as observations, **not** claimed implemented by the single-chunk API. Rust tests
also preserve legacy combined rejection and typed attachment errors. The
initial direct-variable denial failure is preserved in `checks/`; it was fixed
and all three new tests subsequently passed. This is self-comparison evidence,
not independent compatibility certification.

## Checks and boundaries

`checks/{contracts,library,fmt,clippy}.command` and `.log` plus `results.txt`
record independent commands/configuration/outcomes. Affected contract suite:
57 passed; library: 321 passed, including the GET/POST/GET §2.1 regression.
All-target Clippy `-D warnings` and nightly fmt check passed. No Cargo settings
were replaced. Clean container `c59f5d7e-9d41-417b-9c62-02d9112b5210` started
without preheat or sccache. Initial offline build could not resolve the image's
missing registry index. Solution: `cargo vendor --offline --locked` in the member
workspace, transfer source-only vendor archive, configure only source replacement
in the clean container, then `cargo build -p modsec --locked --offline`.
`clean-initial.log` is the uncached a7d14ddf build; `clean-final.log` is the
f12d79d2 source update/build in that same clean environment. Source transfer was
`git diff --binary 41cff9b5 a7d14ddf` then `git diff --binary a7d14ddf f12d79d2`
and `git apply`. Vendor archive SHA256:
`bd9d5524a7c9428689f7fe38a1e8059f2d642b491e355c0edaf28c974b0427e8`.

Dependencies (§6.2): no additions/upgrades; Cargo manifests/lock and FFI build
unchanged. §6.4 direct inventory: no unsafe functions, blocks or impls added or
modified. Indirect inventory: `modsec::detector::detect_sqli` and `detect_xss`
(two unsafe blocks calling unchanged C `modsec_detect_sqli`/`modsec_detect_xss`).
Their safe operator entry can receive retained empty/prefix bytes through phase
2 and subsequent phases; the existing slice and synchronous lifetime contracts
are unchanged. No project unsafe impl exists. PCRE2, XML, hashing etc. use safe
Rust dependency APIs, not additional project-written unsafe objects. Independent
Safety and second-review routing requested through Driver; their conclusions are
HELD pending independent execution, not supplied by ordinary tests.

HELD: multi-chunk Rust append parity, native intervention polling/reentry orders
other than the measured consumed-intervention sequence, processors other than
ordinary text/plain, full official/CRS suites, random integration acceptance,
coverage measurement and unmodified legacy attachment equivalence. T2772 owns
selector/readback projection and T2766 owns form-error initialization; neither
is duplicated. This slice does not close the overall Reject gap.
