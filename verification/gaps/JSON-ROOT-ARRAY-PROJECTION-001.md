# JSON-ROOT-ARRAY-PROJECTION-001 — root JSON array projection

- **Category/status:** implementation increment; scoped native observation/reproducer retained. No general JSON compatibility claim.
- **Scope:** synthetic fruit labels only; explicit phase-1 `requestBodyProcessor=JSON`, ordinary root arrays and nested array/object paths. No automatic processor selection.

## Reproduction

With the public Rust API, select JSON in phase 1, then POST the synthetic body
`[{"label":"apple"},["pear"],"plum",{"label":"lime"}]`. After phase 2
processing the argument sequence is, in order:

```text
json.array_0.label=apple
json.array_1.array_0=pear
json.array_2=plum
json.array_3.label=lime
```

The first label is also exercised by a phase-2 `ARGS:json.array_0.label`
rule that denies with status 403. Reproduce with
`cargo test -p modsec --test request_fields root_json_array_labels --locked`;
the low-level projection and trailing-data error are covered by
`cargo test -p modsec --lib json_root_array --locked`.

The local native reference is the unmodified installed ModSecurity v3.0.17
(`pkg-config --modversion modsecurity` reports `3.0.17`; compile/link flags
come from `pkg-config`). Reproduce the public-API test from the repository root:

```sh
g++ -std=c++17 $(pkg-config --cflags modsecurity) verification/gaps/JSON-ROOT-ARRAY-PROJECTION-001-probe.cpp -o /tmp/json-array $(pkg-config --libs modsecurity)
/tmp/json-array
```

The exact native client is retained as `JSON-ROOT-ARRAY-PROJECTION-001-probe.cpp`; its raw output is retained in `JSON-ROOT-ARRAY-PROJECTION-001-native.out`. The client builds the same four independent rule sets/transactions described above. Raw output:

```text
ARGS:json.array_0.label expected=apple load=2 body=1 hit=1 status=403
ARGS:json.array_1.array_0 expected=pear load=2 body=1 hit=1 status=403
ARGS:json.array_2 expected=plum load=2 body=1 hit=1 status=403
ARGS:json.array_3.label expected=lime load=2 body=1 hit=1 status=403
```

Each independent native transaction explicitly activates JSON in phase 1,
processes this same fruit-only body in phase 2, and tests one candidate keyed
selector with its literal value. All four interventions establish positive
selector observations including a nested array, a scalar array element, and
continuation to the following object sibling. This is bounded native evidence,
not a Rust-vs-native full matrix or a broad JSON parity claim.

The event-parser projection assigns indexes only to unnamed array elements;
object members retain their keys, numeric text remains unchanged, and values
retain the existing byte-backed argument representation. Existing object-root
arrays, empty/null distinctions, configured depth checks, structural errors,
and explicit JSON selection remain covered by adjacent regressions. Native
v3.0.17 observations for nested object/array paths and sibling continuation
motivate the index/path convention; this record does not claim parity for all
root-array values, duplicate keys, or error wording.
