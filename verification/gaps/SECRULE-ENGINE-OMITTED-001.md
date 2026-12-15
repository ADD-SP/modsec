# SECRULE-ENGINE-OMITTED-001

- Category: semantic difference.
- Status: implementation corrected; targeted local regression passes. Independent recheck pending.
- Scope: `SecRuleEngine` omitted from one combined rule stream; explicit modes and last declaration.
- Reference: locally installed, unmodified ModSecurity 3.0.17 (`pkg-config --modversion modsecurity` => `3.0.17`).

## Paired synthetic observation

The native public C++ RulesSet/Transaction probe is `secrule-engine-omitted-native.cpp`;
its captured stdout is `secrule-engine-omitted-native.out`. Build/run:

```sh
g++ -std=c++17 verification/gaps/secrule-engine-omitted-native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/se-mode
/tmp/se-mode
```

The same stream contains a GET predicate writing `TX:fruit=pear` with a message,
then a rule reading that TX value and denying with status 421 and another
message. Native outcomes: omitted mode retains two messages but no intervention;
explicit On intervenes with 421 and retains two messages; Off has no messages or
intervention; DetectionOnly retains two messages without intervention. Off then
On intervenes; On then Off does not. This establishes omitted behavior as
DetectionOnly, not On. Both effective mode orderings were exercised in one
combined stream.

Rust permanent test `omitted_engine_mode_defaults_to_detection_only_and_keeps_effects_scoped`
checks the corresponding omitted-mode outcome, TX value readback, both retained
messages and status via explicit On, plus a fresh POST miss with no TX leakage
or messages. Targeted command: `cargo test -p modsec --test phase1 omitted_engine_mode_defaults --locked`.

Limitations: benign synthetic method/TX rules only; no broader configuration
merge, phase, or CRS claims. Existing suite assumptions that intend blocking
must declare `SecRuleEngine On` explicitly.
