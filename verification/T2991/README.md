# Ordinary multipart no-files limits (T-2991)

## Scope and evidence

Baseline: `2dcda92f161b87913d8d2f60527d3860ee4ad0d1`. This follows the
T-2968/T-2973 residual for `config-body_limits.json#15` (one-based ordinal).
The repository's earlier observation is
`verification/modsecurity-regression/evidence/T2843/cases.jsonl`, ordinal 15.
Historical PR #1419/#1431 artifacts are not reclassified as fresh evidence.

`original.json` preserves the complete official case, including original
expectations. `original.rules` and `original.body` are its exact rule/body
content; the upstream file was not modified. Both engines accept these rules
and effectively configure the explicit no-files cap to 80. Native public API
returns 1 at URI/header/append/body calls, sets REQBODY_ERROR=1 and
INBOUND_DATA_ERROR=1, leaves REQBODY_PROCESSOR_ERROR empty, and returns the
rule's 400 intervention. Baseline Rust successfully loads the same cap, then
returns Continue without a message. See `baseline.out` and `native.txt`.

`reduced.rules`/`reduced.body` remove the file and second part: one ordinary
pear text field, cap 49, 50 counted bytes, 69 body bytes. Native again returns
a 400 rule intervention; baseline Rust returns Continue. The latter was
reproduced in a separate default scratch container at the verified baseline
SHA, copying only test/fixture files: `baseline-reduced.out`.

The native matrix has 324 synthetic configurations/transactions plus the
original: On/DetectionOnly/Off, access On/Off, caps
0/80/117/118/119/121/122/123/160, LF/CRLF, and file values 0/4/12 bytes.
Every row records actual load, explicit effective cap, phase returns,
error/inbound/processor status, rule snapshot when applicable, and intervention.
The LF boundary is 118 and CRLF boundary 122; file data length does not change
it. Off disables evaluation; access Off still finalizes errors/file metadata
without running phase-two rules. All inputs are <=198 bytes, ordinary local
fixtures only. No traffic, resource stress, offensive strings, source changes
to the oracle, or instrumentation.

Native raw stdout artifact: `9b8da502-0863-4152-9d11-c313147b0803`;
raw default server-log stderr: `3e45e483-5124-4cee-9a2c-462c45275912`.
`native.txt` drops only intervention `log=` lines (non-deterministic transaction
IDs/paths); semantic rule message/data remain. There is one transaction per
native process, so no cross-transaction ID merging. `reduced-native.out`
retains the reduced raw intervention. Runtime reports `/usr/local` v3.0.17;
archive digest/toolchain/settings are in `environment.txt`.

## Design

The plain pre-inspection cap cannot count multipart bytes: it would count file
values and suppress parsing before publishing fields. The parser now reports
part-header bytes including terminating blank lines plus text value bytes.
Delimiter lines and their preceding framing newline, and file values, do not
count. The counter is bounded by the supplied slice length; extraction remains
borrowed. Successful finalization applies the explicitly declared cap (including
zero) with strict `>` after parsing, keeping ARGS/FILES and the entire body.
A cap error sets body/inbound error and its diagnostic, but does not fabricate
a processor error or directly reject. Normal rule evaluation decides the
intervention. Successful multipart completion publishes processor status zero.
The same finalization applies with body access Off, and repeated calls do not
erase its retained error status. Ordinary total-limit policy is unchanged.
No rule IDs, fixture paths or expected values appear in production logic.
No dependencies, public API, FFI, or unsafe blocks/contracts change.

## Reproduce

```sh
c++ -std=c++17 verification/T2991/native.cpp $(pkg-config --cflags --libs modsecurity) \
  -Wl,-rpath,/usr/local/lib -o /tmp/T2991-native
python3 verification/T2991/matrix.py >/tmp/T2991-native.out 2>/tmp/T2991-native.err
sed '1d;/^log=/d' /tmp/T2991-native.out >/tmp/T2991-native.txt
diff -u verification/T2991/native.txt /tmp/T2991-native.txt
/tmp/T2991-native verification/T2991/reduced.rules verification/T2991/reduced.body \
  'multipart/form-data; boundary=fruit'
cargo test -p modsec --locked --offline --lib --test phase1 \
  --test request_body_contracts --test early_response_headers \
  --test default_action_groups --test request_fields
cargo clippy -p modsec --all-targets --locked --offline -- -D warnings
cargo +nightly fmt --all -- --check
```

The permanent matrix regression reads native observations, runs two fresh Rust
transactions per row against immutable rules, and checks exact retained
phase-two snapshots where present, typed error/processor accessors, body
retention, and outcomes. Empty-vs-zero Off scalar status is not represented by
the boolean error accessor and is **not** declared equal. Extra-header counter
and malformed-boundary unit tests and invalid configuration checks are Rust
self-tests. Existing total-body limit, submission, borrowing and §2.1
GET/POST/GET regressions remain applicable. Test outputs/checks are reported in
the PR; author checks do not replace independent verification.

## Remaining limits / gates

This is a candidate correction, not independent gap closure. In the exact
original case Rust still retains empty `logdata:%{reqbody_error_msg}`, whereas
native retains the body-limit diagnostic. The typed Rust diagnostic is correct;
this separate macro/logdata gap is explicitly recorded as
`REQBODY-ERROR-LOGDATA-001.json`. The original debug predicate is not used as
proof of complete log equivalence. No full audit/server-log comparison, full
REG/CRS replay, random integration validation, malformed multipart compatibility,
large bodies, unusual filename/header syntax, argument-bound behavior, or
processor-control precedence claim. BodyDecision describes pre-inspection
policy; the post-parse multipart error is read via the transaction accessor and
SecLang state, not a rewritten pre-inspection decision.

No new/modified unsafe object. Potential indirect rule-selection effects can
reach existing detector SQLi/XSS and Geo lookup wrappers: Driver must assess
applicable §6.4 inventory/evidence independently. This report is not Safety
approval. Independent review/native recheck and independent merger decision
remain required. Both structured gaps stay observed/open.
