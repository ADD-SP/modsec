# T-2215 participating-author paired BEFORE evidence

Measured by agent-5239, a participating Designer, **not independent verification**.
Date: 2026-12-17 UTC. BEFORE is actual task workspace.base
`94ad2be147ed42222551de1524822379c449952c`, printed from a clean local disposable
clone `/tmp/t2215-before` of `/workspace`. Production source and Cargo.lock diff
were zero. Only a new scratch example source was added to that disposable clone.
The primary product checkout was untouched. No implementation commits.

## Public provenance and scope

Read all 15 discussion items on public PR #1052, `next_offset:null`, including the
full public issue body #7798466954, retained as PUBLIC-7798466954.md. That body
reports selected RESOURCE.label msg InvalidMacro followed by failed phases but
does not print the exact original macro fixture. The fixtures named
public-reconstructed-* are **new reconstructions from public details**, not the
original experiment, and no private material was requested or used. No original
artifact or archived executable was consumed. The label/key/member alterations
are deliberate ordinary synthetic controls, not the original fixture identity.

Both freshly compiled clients read the **same physical** rules/*.conf, cases.txt,
and inputs.tsv under /tmp/t2215-pairs. SHARED.sha256 freezes their bytes and client
sources for AFTER. Twelve bounded configurations, three ordered transactions
per configuration: a GET /write writer, fresh GET /read reader, second fresh
GET /read reader. Every transaction has an explicitly present empty X-Empty
header. Engine/state/ruleset restart per configuration, not per transaction.
There is no inherited transaction binding; a separate selecting rule runs each
time. Native processURI arguments are URI, method, version. Connection first,
then processURI, header submission, request headers/body, response headers 200
HTTP/1.1, response body, logging. Rust uses corresponding public processing APIs;
empty bodies and no response headers on both. No traffic, intervention calls,
callbacks, instrumentation, policies, corpus, safety or vulnerability testing.

## Actual BEFORE observations

All 12 configurations load on both sides. Native returns 1 at all recorded
stages. Rust's literal and logdata-only controls return Ok(Continue) throughout.
The comparison observes ordered public native tx.m_rulesMessages and Rust
Transaction::messages(); raw phase returns are retained separately.

- `literal-control`: full match, including exact method positive, fruit positive,
  negative guava predicate not logging, fixed literal message/logdata, and later
  phase2/3/logging messages. This rejects an adapter that simply emits nothing.
- `public-reconstructed-msg`: native rule 882004 emits label=apricot in writer
  and both no-write readers. Rust raises State(InvalidMacro("RESOURCE.label"))
  in phase 1, retaining only method/fruit predicate records, then
  State(PreviousExecutionFailed) for phases 2/3/4/5. Native retains phase2,
  phase3 and logging records. This reproduces the *reported phenomenon*, not
  an unavailable exact original fixture.
- `public-reconstructed-logdata`: **already matches BEFORE**, including
  logdata apricot and subsequent phases. Therefore msg and logdata must not be
  assumed to have identical implementation gaps.
- `altered-member`: mulberry/flavor/quince produces native flavor=quince and
  logdata quince; Rust InvalidMacro("RESOURCE.flavor"). General member behavior,
  not a label- or rule-ID-specific issue.
- `bound-absent`: count-zero positive confirms no member; native absent= with
  empty data, Rust macro failure.
- `bound-empty`: count-one confirms present empty member after expanding the
  explicitly empty header; native empty= with empty data, Rust macro failure.
  Empty member and absent member have equal textual expansion but distinct
  public predicate records.
- `wrong-key`: write under nectarine, switch to quince, native wrong= with no
  positive fruit predicate; return to nectarine, native back=apricot. Rust
  fails before return. Keys and transaction reselection are observable.
- `empty-rule-key`: uses existing initcol:resource with explicitly empty header,
  not strict host binding. Native empty-key=apricot; Rust's fruit predicate
  succeeds (selected record exists) but msg InvalidMacro follows.
- `same-rule-write`: native same-rule setvar label=plum is visible to both msg
  and logdata in that rule, and the next rule logs later=plum. Rust macro
  failure prevents those observations. No claim about internal execution order.

Separately retained boundaries, not requested product broadening:
- `unbound-read`: native unbound= and empty data; Rust InvalidMacro. There is no
  unbound assignment here, and no unbound-write semantics are being inferred.
- `empty-operator-boundary`: native empty member matches @streq with an empty
  header-expanded operand (882013); Rust does not emit that predicate even
  before the msg macro failure. This is an operator/operand-context difference,
  separate from the core count-one empty-member expansion observation.
- `empty-rule-key-setrsc-boundary`: initialized TX.empty is empty and
  setrsc:%{TX.empty} produces native selected empty key/apricot, but Rust raises
  InvalidCollectionKey before any msg macro. Existing setrsc key semantics,
  not evidence that the msg fix should alter selector validation.

Full-file observed equality is **2/12 configurations, 6/36 transactions**.
This is behavior comparison, not an assertion pass rate. Adapter sanity
assertions pass separately (compare.py); expected differences are not recast as
compatibility. JSON preserves every transaction, return, message ID/order,
message/logdata value and call stage. summary.txt gives case-level comparison.

## Raw records and normalization

before/*.raw are ordered stdout, before/native.stderr is original native log
output grouped by explicit BEGIN/END case+transaction markers; native-build.log
and rust-build.log record compilation. Client stdout uses lossless hex for msg
and logdata, then normalized JSON decodes ASCII synthetic values. No message
text normalization: exact values/IDs/order/stage are compared. Native 1 and Rust
Ok(Continue) are normalized as continue only as a declared benign-phase success
classification; the raw distinct public return types remain available. Native
connection/URI preparation records are retained but excluded from cross-API
stage comparison because Rust sets URI at Request construction. No addresses,
file/line references or native random transaction IDs enter the semantic
projection. Native original logs retain them, grouped to stable case+tx labels;
different transactions are never merged. This projection does not claim full
error-log/audit parity; no audit sink was configured. Generated wording, native
source locations and resource debug names are not compared as engine identity.

## Commands, checks and limitations

`reproduce.sh LOCAL_REPO 94ad2be147ed42222551de1524822379c449952c before native`
recreates both halves from source (overwrites the selected output directory;
use a copy to preserve originals). For an AFTER commit, run the same script with
that exact SHA and `after`, without native: comparison reuses the fixed native
BEFORE records on identical frozen inputs. Compare.py references before/native.raw.
SHARED.sha256 verifies the exact same physical files; do not regenerate inputs
between BEFORE and AFTER. Initial commands were equivalent direct invocations:

```
git clone --quiet --no-hardlinks /workspace /tmp/t2215-before
git -C /tmp/t2215-before checkout --detach 94ad2be147ed42222551de1524822379c449952c
cp rust.rs /tmp/t2215-before/crates/modsec/examples/t2215_paired.rs
(cd /tmp/t2215-before; RUSTFLAGS='-D warnings' cargo run --locked -p modsec --example t2215_paired -- /tmp/t2215-pairs)
g++ -std=c++17 -O0 native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2215-native
/tmp/t2215-native /tmp/t2215-pairs
python3 compare.py before
```

Build: locked Rust example+affected library compiled, -D warnings, success;
C++ source compiled against pkg-config modsecurity, success. Tests: only paired
experiment and adapter assertions; no cargo test, official suites, workspace
regression, Clippy, formatting, coverage or safety work run by this Designer.
versions.txt is explicitly allowlisted, not an environment dump. Runtime native
whoAmI reports ModSecurity v3.0.17 (Linux). Official archive SHA matches Appendix A.
Installed library/source unmodified; no production libmodsecurity dependency.

Exploratory attempts are retained in exploratory/, empty-literal-attempt/,
empty-operator-attempt/, pre-scope-refinement/. Missing TX expansion initially
caused unrelated Rust MissingVariable, not a valid empty-member control. Literal
empty setvar and empty literal @streq argument failed loading on both sides;
these were corrected to explicit empty-header expansion. Native parser error
text polluted stdout in one rejected-rule attempt, breaking that attempt's
comparison parser. Only final valid loaded inputs/results above support the
claims. An initial standalone Cargo client resolved its own dependency lock;
its output was discarded and is NOT evidence; final Rust used original source
workspace Cargo.lock with --locked. Original standalone attempt logs remain
locally but are not part of the public-ready package. No product issue was
"fixed" by these fixture corrections, and no failed attempt is counted as
successful measurement.

Limits: finite local ordinary synthetic fruit pass/log only; no chain, expiry,
unset, tags, captures, unsupported macro forms, real policies or full engine
conformance. Unknown/unrelated contexts must remain outside claims. No host
binding API parity, state-provider semantics, session/credential/identity scope,
performance or unsafe conclusion. AFTER remains pending an exact production
checkpoint request. Participating-author evidence cannot replace independent
review or verification.
