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

Native output. The first matching rule denies with status 410 and the later rule would deny with 411; observing 410 is a discriminating public outcome proving the first unit's rule executes first. `messages=` is not used as evidence (this probe does not retrieve native match messages):

```
ordered accepted first_rules=1 second_rules=1 phase1=1 intervention=1 status=410
 duplicate first=1 second=-1 error=Rule id: 995912 is duplicated
unsupported_chain first=1 second=-1 error=Rules must have an ID. File: chain-second.conf at line: 1
```

Rust public API: `cargo test -p modsec --locked --test method_units` passes 8 tests. `first_matching_unit_rule_wins_before_later_deny` mirrors the native discriminating statuses and observes 410, not 411, plus the first rule's message. `first_and_second_unit_rules_retain_source_order_and_origin` separately proves both rules match PEAR and the first message precedes the second; the second rule denies with status 411. `duplicate_ids_across_units_are_rejected` rejects ID 995912 and attributes the diagnostic to `second-fruit.conf`. `rejects_out_of_scope_directives_and_preserves_origin_diagnostic` rejects chain composition with source attribution. The earlier `first_explicit_mode_controls_distinct_method_unit` verifies first explicit engine mode remains authoritative, not altered by this comparison.

| Case | Native independent loads | Rust public API | Assessment |
|---|---|---|---|
| Ordinary rule in each unit; PEAR | Both calls accept (1 rule each); status 410 from first rule rather than later status 411 | First-rule status 410 observed, later status 411 not reached; separate test confirms both messages in source order | Compatible for tested acceptance/order/effect; native ordering is inferred from discriminating public intervention, not message enumeration |
| Duplicate ID 995912 | First accepts, second rejects | Rejects; source is second unit | Compatible rejection; diagnostic text differs |
| Unsupported chain composition | First chain-bearing unit loads; a continuation lacking an ID in the second independent load is rejected (no cross-load continuation) | Chain action is rejected as unsupported at its source | Both fail to compose a chain across units; native's reported missing-ID diagnostic is its loader behavior |

The native probe's chain case deliberately supplies a continuation with no ID: its separate load fails in the second call, rather than continuing the prior unit's rule. The Rust test checks rejection of chain syntax, not byte-identical diagnostic wording. These are targeted examples only; they do not establish general grammar, arbitrary file composition, or full v3.0.17 compatibility. No changes to startup policy, exclusions, action overrides, shared stores or disabling behavior were tested or made.
