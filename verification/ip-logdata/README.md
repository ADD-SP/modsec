# Literal collection logdata (T2908)

## Design and scope

Verified base `e004aee19701ef9de863d23c588474fc4e8ffa43` includes merged
#1402; initial workspace `72a6711b58d7353cdafdbf7d7ab3dac61b101c69` was
fast-forwarded before implementation. Engine fix:
`7867ce85ab1d261f9de80eaecf4b34ad1d736b1a`.

The retained-text tokenizer passes each original macro separately to the
logdata resolver. IP and RESOURCE collection reads previously inserted their
values into a staging template which was parsed again. Return those values as
bytes directly instead: inserted percent/brace text, unknown macro-looking
text, binary data and empty values are data, never a new template. Other macro
families, original-token validation, missing-member behavior, flat nested
selectors and singular/plural match contexts keep their existing paths. No
assignment resolver change. #1406's author confirmed that its ordinary renderer
consumes expanded retained bytes without another expansion; no renderer conflict.

Regression scope: direct dot/colon readback, adjacent ordinary expansion,
explicit stored-value predicates, nested-selector controls, related request
header messages, repeated transactions reading prior IP literals, binary/NUL,
empty/missing values and existing invalid-member tests. RESOURCE has the same
staging root cause and is included. Existing intentional original-template
expansion remains enabled (`TX.fruit` still yields `pear`).

Limits: this is not general collection macro support in **message templates or
assignment operands**. An attempted test combining `msg:%{IP.copy}` and
`setvar:TX.readback=%{IP.copy}` returned `State(InvalidMacro("IP.copy"))`;
those separate resolver paths are not modified. Explicit readback here uses an
ordinary IP predicate, not a claim that TX assignment from IP works. No full
logging/debug/audit equivalence, upstream-suite completion, random verification,
§2.2 transition, coverage threshold or final acceptance is claimed.

## Actual evidence and reproduction

Artifact `f6eebc45-aa85-4d7f-9ca6-92b1850bd2e7`, SHA-256
`c39889b151095d51ec3ca0a52e0b6580cc4696f6b353bc17edc50d56754607e8`,
contains exact inputs, raw local paired frames, isolation commands and environment
files, summaries, versions and build/test logs. Pristine installed v3.0.17 public
API only; no oracle patch. The tarball hash is checked in the version log against
Appendix A. Original T2896 cases and expectations are unchanged.

Before: 13/14 targeted pairs agree; `single-pass` stores `%{TX.fruit}` on both
sides (predicate-confirmed), but Rust logdata says `pear`. After: 14/14 agree,
including the original counterexample. Ten additional fixed benign IP/RESOURCE
pairs agree on reliable completion, status and retained messages. Raw other
channels are retained but not certified by this comparator. Four probe tests
include equal/different/status/process/missing-observation controls. The fixed
inputs are not a random generator or a replacement for official tests.

```sh
export CARGO_NET_OFFLINE=true
cargo test -p modsec --test collection_state --locked --offline
cargo test -p modsec --lib --locked --offline
cargo build -p modsec-reference-regression-replay --locked --offline
c++ -std=c++17 verification/modsecurity-regression/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/t2896-native
python3 -m unittest discover -s verification/ip-logdata -p 'test_*.py'
python3 verification/rule-msg-ip/reproduce.py /tmp/T2908-original-new
python3 verification/ip-logdata/reproduce.py /tmp/T2908-variants-new
```

Checks are distinct: full affected suite 133 passed; library 343 passed; after
adding RESOURCE byte assertions, focused library tests 3 passed and integration
module 4 passed. Clean unpreheated container build of exact engine sources at
7867ce85 passed, locked/offline with inherited flags; initial missing local
json-event-parser cache failed, then copying only the existing local Cargo
registry cache resolved it. No target removal or network fetch. Workspace tests
(including §2.1), Clippy and nightly fmt run separately in job
`job-0000000000005038` on 7867ce85; do not infer their outcome from affected tests.

## Engineering scope

No dependency/lockfile changes (§6.2: no new direct/transitive versions).
No public API change. No new/modified unsafe function, block or impl. Author's
§6.4 indirect scope assessment: existing collection read/lock/Vec ownership and
retained token/macro routines; the early return avoids another macro-resolution
pass, introduces no FFI call and changes no Send/Sync, borrowed-request or FFI
lifetime contract. Independent Safety assessment on the published head remains
required; this is not a safety proof. The structured Gap stays open pending
independent verification and merge.
