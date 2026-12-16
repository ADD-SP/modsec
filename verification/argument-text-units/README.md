# Ordered independent ARGS_GET text units

This narrowly extends `Engine::load_method_sources`: ordinary named `ARGS_GET:fruit` text equality rules are compiled in unit order using existing parser, target handling and transformation implementations (`t:trim,t:lowercase`). It is not a wrapper over a combined stream. `ConfigSource` labels remain diagnostic origins, including repeated labels. A failed candidate returns a source-labelled `SourceError`; immutable Rust candidates do not alter earlier rulesets. In contrast, native `RulesSet::load(text, ref)` mutates one ruleset per call: successfully loaded rules remain there if a later call fails. This API does not merge shared configuration, update actions or mutate a live ruleset.

## Reproduction

From repository root in the supplied local environment:

```sh
pkg-config --modversion modsecurity
c++ -std=c++17 verification/argument-text-units/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/native-argument-text-units
/tmp/native-argument-text-units verification/argument-text-units
cargo test -p modsec --test method_units --locked
```

The native client invokes the unmodified v3.0.17 public `RulesSet::load` three successive times with separate fixture files and source refs (never concatenated). The Rust integration test compiles those identical file bytes as separate labeled `ConfigSource`s in one immutable candidate; it verifies hit, miss and first-match ordering. Fresh synthetic local URIs only; no network target or server.

## Observation and limits

Environment: `pkg-config --modversion modsecurity` = `3.0.17`; C++17 client linked using pkg-config; Rust version/dependencies are the checkout and `Cargo.lock`. Native raw output: `loads=0,1,1`; `?fruit=%20PEAR%20` yields one logged rule message for ID 996050 (`pear-hit`); `?fruit=plum` yields zero. Native emits its normal benign server-log diagnostic. Rust raw test observations: trimmed mixed-case pear matches and emits `pear-hit`; plum emits no messages; duplicate matching ordered rules deny with first ID 996042/status 423. Other regressions cover source order, repeated labels, duplicate IDs, boundary isolation and invalid later units.

This is a small positive/miss/order sample, not a general grammar or complete v3.0.17 compatibility claim. Native mutation after an invalid later load is not asserted by this new probe. Existing Rust tests separately prove a prior immutable ruleset/live transaction remains usable after a candidate load error. No shared configuration or action update semantics are in scope.

## Bounded phase-1 transformation default

The same ordered API accepts at most one candidate-wide phase-1 `SecDefaultAction` with `pass,log` and the existing `lowercase`/`trim` transformations. The default can occur before or after ordinary phase-1 `REQUEST_METHOD` or named `ARGS_GET` rules and applies to matching rules through the existing compiler. It is not one default per source. Unsupported actions/transforms and a second default produce a typed, source-labeled error; this deliberate immutable-candidate restriction is not a claim that native repeated independent loads reject duplicate defaults. It is not arbitrary mutable policy loading. The permanent regression exercises before/after rules, hits/misses/fresh transactions, transformations, and rejection. The participant native source, fixtures, commands, raw outputs and limits are preserved under `native-ordered-evidence/`; see its bilingual README and the §5.5 record `gaps/default-action-crs.md`. Only synthetic local fruit cases are used.

The checked-in `native-ordered-evidence/` preserves native source, exact fixture bytes, runner and raw stdout/stderr/status. Its README records the separate `RulesSet::load` calls, public readbacks, ordered rules/messages, fresh hit/miss/hit observations and bounded limits. Same-phase duplicates in one physical source reject natively, while the same source loaded twice accepts twice; the Rust immutable candidate reports a typed error for its second candidate-wide default. This is an intentional Rust contract boundary, not a claim of matching native duplicate behavior.
