# Two independent method-rule units: v3.0.17 / Rust paired evidence

This is a local, benign conformance probe for the bounded method-unit loader. It uses only the synthetic method label `PEAR`; it sends no traffic. The native program calls the installed v3.0.17 public `RulesSet::load` twice on the same ruleset, passing each source independently (never concatenated). The Rust side is the public API integration target `crates/modsec/tests/method_units.rs` and calls `Engine.load_method_units` with two separately labeled `ConfigSource`s.

## Reproduce

From the repository root, with the supplied native installation available:

```sh
pkg-config --modversion modsecurity       # 3.0.17
c++ -std=c++17 verification/method-units/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/native-method-units
/tmp/native-method-units
cargo test -p modsec --locked --test method_units
```

Reference environment: installed unmodified libmodsecurity 3.0.17 (`pkg-config` resolves `/usr/local`); Rust package and dependency versions are those pinned by this checkout's `Cargo.lock`. The C++ probe uses only public headers and API. Inputs are embedded in the C++ source and in the Rust integration target; no generated/hidden cases or external resources are required.

## Results

Native output (the library emits one expected warning log for the first `pass,log` rule):

```
ordered accepted first_rules=1 second_rules=1 phase1=1 intervention=1 status=411
 duplicate first=1 second=-1 error=Rule id: 995912 is duplicated
unsupported_chain first=1 second=-1 error=Rules must have an ID. File: chain-second.conf at line: 1
```

Rust public API: `cargo test -p modsec --locked --test method_units` passes 7 tests. `first_and_second_unit_rules_retain_source_order_and_origin` proves both rules match PEAR and the first message precedes the second; the second rule denies with status 411. `duplicate_ids_across_units_are_rejected` rejects ID 995912 and attributes the diagnostic to `second-fruit.conf`. `rejects_out_of_scope_directives_and_preserves_origin_diagnostic` rejects chain composition with source attribution. The earlier `first_explicit_mode_controls_distinct_method_unit` verifies first explicit engine mode remains authoritative, not altered by this comparison.

| Case | Native independent loads | Rust public API | Assessment |
|---|---|---|---|
| Ordinary rule in each unit; PEAR | Both calls accept (1 rule each); both match, intervention 411 | Both sources load; both messages observed in order; deny 411 | Compatible for tested acceptance/order/effect |
| Duplicate ID 995912 | First accepts, second rejects | Rejects; source is second unit | Compatible rejection; diagnostic text differs |
| Unsupported chain composition | First chain-bearing unit loads; a continuation lacking an ID in the second independent load is rejected (no cross-load continuation) | Chain action is rejected as unsupported at its source | Both fail to compose a chain across units; native's reported missing-ID diagnostic is its loader behavior |

The native probe's chain case deliberately supplies a continuation with no ID: its separate load fails in the second call, rather than continuing the prior unit's rule. The Rust test checks rejection of chain syntax, not byte-identical diagnostic wording. These are targeted examples only; they do not establish general grammar, arbitrary file composition, or full v3.0.17 compatibility. No changes to startup policy, exclusions, action overrides, shared stores or disabling behavior were tested or made.
