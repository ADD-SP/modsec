# Static ordinary decimal identifier lists

Scope: offline functional compatibility of ASCII-space-separated static
`SecRuleRemoveById` identifiers on **only synthetic garden-label pass/log
messages**. No actual policies, security scenarios, external traffic, official
suites, instrumentation or general library tests are involved.

## Design and results

The existing Logos/PEG statement path already preserves the directive body.
Previously, compiler lowering split on commas only, then treated an entire
space-separated list as one integer. A small PEG production now recognizes
nonempty borrowed operands separated by ASCII spaces within each existing
comma group. Existing numeric/range validation and inclusive selection are
unchanged. No production dependency, API, evaluator or log-delivery change.

The release implementation's `RulesExceptions::load` splits on ASCII space;
therefore **this increment does not generalize to arbitrary whitespace**.
Quoted operands, tabs between identifiers, numeric-prefix quirks, comma
compatibility with native, exotic numeric forms and general error parity are
not claimed. Existing Rust comma support is deliberately preserved and tested
locally, not presented as native-compatible. Mixed single/range lists follow
the same generated token separation and existing range validation.

At baseline `cd9d479feb2ea2ac08109d537347b224831c03c9`, native accepts
`list.conf` and `minimal.conf`, while Rust rejects with an invalid operand.
`evidence/rust-before.raw` preserves that baseline; the source-only evidence
commit adds the replay clients without changing engine behavior. Public
#1229 comment 7820980792 is the original adjacent report; the accessed T-2554
checkout was pinned to `0beea8a892cf176c7cfca9f2fac9ea5c4361edae` (no files
from that checkout were used).

Ten paired fixtures now agree in acceptance, each header-phase continuation,
ordered host-delivered messages and retained messages over GET/POST/GET
independent transactions sharing one compiled ruleset. Covered: no selector,
single, two IDs versus separate directives, range, mixed range/list,
unmatched numeric boundaries (0 and i32::MAX), leading zeros/repetition,
one-rule minimized case, and one normal invalid word. Raw native and Rust
outputs are retained without timestamp/ID normalization. Comparison ignores
only the native runtime banner and diagnostic prose; rejection itself is
compared. Invalid native/Rust messages remain in raw outputs.

Permanent grouped tests live in `message_logging::static_id_list`, four
individually selectable tests including unchanged Rust comma behavior,
pre-declaration ordering, line/type diagnostics, empty/malformed ordinary
syntax, reversed ranges and numeric overflow. A newly authored empty-operand
test initially assumed the directive-specific diagnostic; it was corrected
to the existing generic syntax diagnostic, with typed Syntax and line 2
assertions retained. No existing assertion or test entry point was removed.

## Reproduction

Use the supplied isolated development image, installed unmodified v3.0.17,
stable Cargo, nightly rustfmt, inherited flags and locked dependencies:

```sh
python3 verification/static-id-list/run.py
python3 verification/static-id-list/compare.py
cargo test -p modsec --test message_logging --locked static_id_list
cargo test -p modsec --test message_logging --locked diagnostic_chronology
cargo test -p modsec --test phase1 --locked three_independent_transactions
cargo build -p modsec --locked
cargo clippy -p modsec --all-targets --locked -- -D warnings
cargo +nightly fmt --all -- --check
```

The last three checks are recorded separately at the final head; the locked
build additionally runs in a clean=true isolated container. §2.1 is the sole
explicit mission acceptance exception to the otherwise pass/log-only inputs.
No workspace or general library test suite is run. Native build command is
in `run.py`; only this directory's fixtures are read. `evidence/versions.txt`
and `provenance.txt` contain narrowly allowlisted version/source checks.

## Safety and limits

§6.4 direct and indirect object inventory: **zero affected**. Only safe
PEG parsing and safe compiler selector enumeration change; existing integer
bounds, immutable compiled selector representation and resource contracts
remain intact. No unsafe block/function/impl, FFI boundary, trait guarantee,
foreign resource lifecycle, dependency invariant or concurrent execution path
is changed. The reference C++ client is verification-only and uses the
unmodified installed public API. This is not a safety proof or broad syntax
compatibility claim. Author comparisons do not replace independent review or
integrated verification. Gap `STATIC-ID-LIST-001` remains open pending those.

## Later scoped evidence (2026-12-17)

The pending/excluded statements above describe this increment's historical evidence,
not the latest disposition of every related scope. See the [layered compatibility
note](../../docs/ordinary-delivery-compatibility.md) for later fixed-main independent receipts,
permanent-regression links, narrowly closed records and still-open limits.
This does not expand the original measurement or claim general compatibility.
