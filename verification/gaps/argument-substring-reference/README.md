---
id: ARGUMENT-SUBSTRING-REFERENCE-001
category: missing-functionality
status: partially-implemented
scope: ordinary argument substring rule-log reference facts
found_at: 2087e611f079c0377367fbfb8969befabb0a4a54
task: T-2467
regression: crates/modsec/tests/message_logging/argument_substring.rs
independent_reverification: pending
---

# Evidence and remaining scope

Before this increment, ordinary argument Contains matches exposed no supported
`message_match_reason`; native 3.0.17 exposed operator spans and variable origins
in `m_reference`, rendered by `RuleMessage::errorLog()`. Root cause: parsed
argument storage and evaluation retained only decoded name/value bytes, not source
origins or successful substring spans. The fix records origins during the actual
parser split and spans during actual successful Contains evaluation, preserving
candidate slice identity through selection. This is production propagation, not
the participating Designer's detached prototype.

## Permanent benign examples

Same complete rules and input are used on both sides: engine On, phase-1
`ARGS_GET:fruit @contains pear`, `id:246701,pass,log,t:none,msg:'fruit label'`.
Both sides explicitly clear defaults with `t:none` on the principal examples.
No external traffic, detection rules, official corpus, instrumentation or patched
native library is used. `native.cpp` is a local public-API callback client only.

| URI | Native reference | Rust reference |
| --- | --- | --- |
| `/basket?fruit=pear` | `o0,4v18,4` | same |
| `/basket?fruit=ripepearpear` | `o4,4v18,12` | same |
| `/basket?fruit=plum&fruit=ripepearpear` | `o4,4v29,12` | same |
| `/basket?fruit=ripepearpear&fruit=plum` | `o4,4v18,12` | same |
| `/basket?fruit=plum` | no delivery | no message/reason |
| `PATCH /?a=&fruit=pearpear&b=` (bare ARGS) | `o0,4v17,8` | same |
| `/basket?fruit=pear&fruit=pear` | `o0,4v29,4o0,4v18,4` | intentionally unsupported explanation |

All eligible examples continue without intervention; native URI/header processing
returns 1,1 and Rust returns Continue. Tests check message count, subject bytes,
selected identity, context transaction association, callback occurrence/reference,
repeat-call idempotence and fresh-transaction isolation. Empty values, absent
queries, encoded values, transformations, multiMatch, names, host-provided values,
and a parser byte-limit error are covered. Existing behavior is retained.
Raw native `REF`, `MATCH`, `LOG`, load result and stage returns are in `native.out`.
Raw Rust targeted assertions and public facts are in `rust.out`. Only the reference
field and applicable match/outcome metadata are compared; raw nondeterministic
native unique IDs are retained, not normalized. Not a full error-log comparison.

## Reproduce

From the repository root in the prescribed image:

```sh
c++ -std=c++17 verification/gaps/argument-substring-reference/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o /tmp/argument-substring-native
/tmp/argument-substring-native '/basket?fruit=pear'
/tmp/argument-substring-native '/basket?fruit=ripepearpear'
/tmp/argument-substring-native '/basket?fruit=plum&fruit=ripepearpear'
/tmp/argument-substring-native '/basket?fruit=ripepearpear&fruit=plum'
/tmp/argument-substring-native '/basket?fruit=pear&fruit=pear'
/tmp/argument-substring-native '/basket?fruit=plum'
/tmp/argument-substring-native '/?a=&fruit=pearpear&b=' ARGS PATCH
cargo test -p modsec --test message_logging --locked argument_substring -- --nocapture
```

Version/flags/source archive identity are in `environment.txt`. Library identity
is independently printed by the unmodified native public `whoAmI()`. Source
rationale: v3.0.17 `transaction.cc::extractArguments/addArgument/processURI`,
`operators/contains.cc::evaluate`, `operators/operator.h::logOffset`,
`rule_with_operator.cc` successful operator branch, `VariableOrigin::toText`, and
`rule_message.cc` ref rendering. No dependency additions or updates.

## Deliberate omissions (gap remains open)

Multiple successful physical values require native reference ordering distinct
from evaluation/action order. Name, transformed (including trimmed), decoded,
body/form, dynamic/empty-operand, negated, chain, multiMatch, target-update and
later-phase paths are not claimed. Non-origin-form, fragment/plus/encoded URIs
are excluded. These matches must not receive fabricated origins. All other log
fields/rendering and audit/debug observation are outside this increment.

The table is author self-comparison, not independent verification. Independent
Reviewer/Merger records and final exact-head build/test/fmt/Clippy evidence are
reported on the PR. No gap closure is claimed before independent review, and the
omitted ranges remain missing even after this narrow slice is confirmed.

## T-2604 follow-up: multiple hits and lowercase

The earlier table and outputs above describe the original partial implementation.
T-2604 extends its safe metadata propagation to multiple physical hits and one
built-in lowercase transformation without changing evaluation or singular match
selection. See [the follow-up record](multiple-lowercase/README.md) for fresh paired
inputs, before/after observations, permanent tests, ordering rationale and limits.
The earlier equal-pear unsupported assertion is now a positive permanent regression;
all other earlier assertions remain. General omitted ranges remain open.

## T-2666 follow-up: immediate deny retention

A distinct early-return propagation defect is recorded as
[T2664-DENY-REASON-001](immediate-deny/README.md). Fresh public API garden-label
measurements show native retains substring references on deny without a server-log
callback. The fix shares existing reason projection with continuing actions,
retaining status, association and reference order. Independent confirmation remains
pending; this does not close the parent gap or expand supported origin inputs.
