# Ordinary header projection and capture follow-through (T-2564)

## Provenance and scope

Fresh, independently authored public C++ and safe Rust consumers, ordinary local
in-memory garden labels only; no HTTP traffic, official corpus, historical
captures, instrumentation, chain or multiMatch work. Installed unmodified
ModSecurity reports pkg-config 3.0.17. Appendix A release archive SHA-256:
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Runtime version is checked separately below. Compiler: Debian GNU C++ 14.2.0-19;
Rust 1.100.1 (20ddd0171), Cargo 1.100.1, nightly rustfmt 1.12.0
(cb1dc3302d). Inherited Cargo flags; no dependency, feature or toolchain changes.

Production BEFORE is assigned integrated main
`edc150fff08b023144f65b0ad53e58c794a5eb8b`; source-only consumer/evidence
checkpoint `e4a068e544128d27087a0b21dc4e7987bdeabd70` has identical production
code. Production AFTER is `2aa48cbe6ad04f56cee5022174ce161a39097575`.
This is author-side finite QA, not independent §5.1 verification or closure.

## Inputs, commands and observations

Run from a checkout of the desired revision:

```sh
sh verification/header-garden/reproduce.sh /tmp/header-garden
```

Both consumers read the same physical `*.conf` and `inputs.tsv`. Each config
loads once and creates nine fresh transactions with identical headers supplied
to request and response. Every transaction processes request headers/body,
response headers/body, then logging. Native requires every phase return 1;
Rust requires successful public phase results. `D` records structured callback
delivery, `R` records retained messages, `T` delimits transaction identity.
Only message/data fields are projected; no nondeterministic ID or timing data
is recorded, merged, or normalized. Native and Rust return types are not
numerically equated. Exact phase return values are not serialized.

Twelve configs cover request/response values and NAMES with bare, literal,
and pattern selection: 108 paired transactions, 540 completed phase calls per
implementation per run. Inputs include X-Herb / X-Leaf with case variants,
interleaved repeated fields, swapped orders, present empty values, nonmatching
and absent fields, empty transaction, and Orchard / Basket.
`before/` preserves actual failures. `after/` preserves actual agreeing
outputs: all 12 complete streams byte-equal. This comparison does not claim
other log fields, audit/intervention observations, arbitrary rule actions,
operator traversal side effects, full TX enumeration, or universal parity.

The original BEFORE Rust client was temporarily compiled into the shared
request_fields binary; its unchanged functional body is now the standalone
`crates/modsec/examples/header_garden.rs`. Captured output filtered only
Cargo/test-harness lines (allowlist `LOAD`, `T|`, `D|`, `R|`).
The standalone reproduction emits these records directly. Native source is
`native.cpp`; both builds and all runs succeeded. An initial draft path
separator containing an extra '=' was rejected by native and corrected on both
before collecting the retained comparison. Initial relative Cargo test input
paths were corrected to absolute paths; those setup failures are not counted.

## Separate causes and implementation

1. Literal NAMES later spelling (#1154 comment 7820706153): lookup retains
   physical name bytes correctly, and immediate logdata agrees. With X-Herb,
   X-Leaf, x-herb, native effects visit x-herb then X-Herb while Rust previously
   visited X-Herb then x-herb. Thus this is replay order, **not case folding**.
   Reverse literal NAMES effect contexts as complete name/value pairs.
2. Pattern values and NAMES: physical selector traversal previously drove
   request effects and response NAMES effects. Native uses the dictionary
   projection. Select scalar match and effect order with the existing safe
   collection policy, without reordering caller data.
3. SELECTOR-A2-HEADER-CAPTURE-001 (#1096 comment 7820786491): regex traversal
   retained only the first successful capture while metadata/effects advanced.
   Retain each successful bare/pattern header capture, then choose the final
   pattern capture by the same projection index as its physical candidate.
   Ranges and transformed subject remain paired. Literal value capture and
   existing response-value projection remain unchanged.

These are adjacent but separately tracked causes. No general lowercasing fix,
global capture reversal, or mixed-selector change is justified.
All new behavior is gated on an ordinary positive single header selector,
excluding chain, multiMatch, target updates, negative regex, and mixed families.

`minimized/capture.conf` removes mixed replay completely and retains the named
Orchard/Basket failure. Native output is in `minimized/capture.native`.
Reproduce with the compiled native client and `minimized/inputs.tsv`.
The permanent active `request_fields::header_garden` module asserts exact
native retained/delivered records, public TX state, later readback, response
phase availability, transaction isolation, the minimized Basket capture, and
invalid regex load error. It reads immutable native expectations, not the
current Rust output. Select it with:

```sh
cargo test -p modsec --test request_fields --locked header_garden
```

The #1096 author's existing ignored regression is not in the assigned main
checkout. Its author agent-5897 has been concretely asked to preserve and enable
it after this fix integrates. Our own passing protection does not depend on
that future step. Original gap/evidence remain preserved, not replaced.

## Direct and indirect §6.4 inventory

Changed production file: evaluate.rs only. No dependencies, public contracts,
FFI declarations, unsafe functions/blocks/impls, or ownership/lifetime
representations changed. Affected project paths: ordinary_header (new safe
classifier), evaluate::request_headers candidate capture and scalar selection,
both existing ordinary TX assignment scheduling routes, native_order_indices,
variables::collection_indices -> collection_order::indices, state TX writes
and macro/logdata expansion, retained and delivered message construction.
These are safe Rust; the old CXX header bridge is absent at this base.
Regex matching still uses regex::Regex through the safe pcre2 API: no added
regex calls, altered subjects, or FFI ownership contracts. No changed or
indirectly affected **project-authored unsafe object** identified.
Existing unrelated detector/XML/clock wrappers are not assessed or claimed
cleared. Assigned second independent reviewer must assess this inventory;
ordinary functional tests are not Safety evidence or a safety proof.

## Limits and open work

Keep gap records open pending independent exact-head and integrated
verification. Other #1154 residuals (argument-name patterns, mixed-case TX
labels), broader header unions/exclusions/counts, custom operator ordering,
rehash/collision universality and chain/multiMatch are not fixed or claimed.
No full workspace/clean build/Clippy/fmt outcomes are inferred from the
comparison. Separate check receipts must state exact revision and command.
