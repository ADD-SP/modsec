# ARGS-NAMES-JSON-001 — named selector behavior for JSON arguments

- **Category/status:** confirmed native-versus-Rust behavior difference; unresolved.
- **Reference:** unmodified installed ModSecurity v3.0.17 (`pkg-config --modversion modsecurity` => `3.0.17`; `pkg-config --cflags --libs modsecurity` => `-I/usr/local/include -lmodsecurity`). The C++ public-API reproducer is `ARGS-NAMES-JSON-001-probe.cpp`.
- **Scope:** benign synthetic query and JSON inputs only. No CRS transactions, attack inputs, or external traffic.

## Reproducer

**Reproducer correction:** the initial checked-in C++ probe passed the HTTP
version as the `method` parameter and the method as the version parameter to
`Transaction::processURI(uri, method, version)`. Those earlier observations
are invalid as a same-condition comparison (although the program did execute
and the reported outcomes are retained as historical output below). The
project-owned probe has been corrected; upstream v3.0.17 was not modified.

```sh
g++ -std=c++17 $(pkg-config --cflags modsecurity) verification/gaps/ARGS-NAMES-JSON-001-probe.cpp -o /tmp/args_names_json $(pkg-config --libs modsecurity)
/tmp/args_names_json
```

Every ruleset loads all declared rules (`load=1` for query, `load=2` for JSON); JSON body processing returns `1`. Each case uses a fresh transaction. The rule predicates use ordinary `@contains` checks to avoid relying on exact-value formatting.

Native v3.0.17 output after correction, with normal `GET`/`POST` and
`HTTP/1.1` arguments:

```text
query-name load=1 body=0 hit=1 status=403
query-value load=1 body=0 hit=1 status=403
json-top-name-aggregate load=2 body=1 hit=1 status=403
json-top-name load=2 body=1 hit=0 status=0
json-nested-value-aggregate load=2 body=1 hit=1 status=403
json-nested-name-aggregate load=2 body=1 hit=1 status=403
json-nested-name load=2 body=1 hit=0 status=0
json-prefixed-name load=2 body=1 hit=0 status=0
json-nested-value load=2 body=1 hit=0 status=0
```

Thus the native query named selector and ordinary query value selector both work. For JSON, aggregate `ARGS_NAMES` and aggregate `ARGS` positive controls match the submitted names/values, but the corresponding `ARGS_NAMES:<key>` selector misses for top-level `fruit` and nested `grove.plum`. A prefixed `ARGS_NAMES:JSON.grove.plum` candidate also misses; this miss alone does not establish selector key-prefix semantics.

The Rust-side cases are preserved as the public-API test `crates/modsec/tests/args_names_json_probe.rs`; rerun with `cargo test -p modsec --test args_names_json_probe --locked`. The existing query selector control is `cargo test -p modsec --test request_fields named_argument_names_select_names_without_changing_aggregate_or_values --locked`. Both targeted commands passed. On the same revision, the Rust public `Engine`/`Transaction` API was exercised with JSON activated in phase 1 and rule predicates on the resulting argument names. With `{"fruit":"ripe"}`, `ARGS_NAMES:fruit @streq fruit` intervened (403). With `{"grove":{"plum":"ripe"}}`, `ARGS_NAMES:grove.plum @streq grove.plum` intervened (403), while `ARGS_NAMES:JSON.grove.plum @streq JSON.grove.plum` continued. The regular query public-Engine selector test `named_argument_names_select_names_without_changing_aggregate_or_values` passes (`cargo test -p modsec --test request_fields named_argument_names_select_names_without_changing_aggregate_or_values --locked`). These Rust observations match the native query control but differ on JSON named selection.

The Rust extractor exposes nested key `grove.plum` (not `JSON.grove.plum`); native source `src/request_body_processor/json.cc` constructs `path + data` and calls `addArgument("JSON", ...)`. The public native aggregate positive control observes `grove.plum` in `ARGS_NAMES`. Still, named native selector misses for both unprefixed and prefixed nested candidates mean the native prefix-specific selector behavior is **not** established. Do not infer that the native key has a `JSON.` prefix from these misses.

## Follow-up: corrected selector semantics (2026-12-18)

Fresh native rerun on source checkout `ce2ace480e65aad1dc8fee13a05b2c7f72cf98b9`:

```sh
g++ -std=c++17 $(pkg-config --cflags modsecurity) verification/gaps/ARGS-NAMES-JSON-001-probe.cpp -o /tmp/fresh_names $(pkg-config --libs modsecurity)
/tmp/fresh_names
```

Installed unmodified reference reports version 3.0.17. Raw observations: query-name/query-value `load=1 body=0 hit=1 status=403`; JSON top unprefixed aggregate and `ARGS_NAMES:fruit` `load=2 body=1 hit=0 status=0`; prefixed aggregate positive control `load=2 body=1 hit=1 status=403`; nested `ARGS_NAMES` unprefixed aggregate `hit=0`, prefixed aggregate `hit=1`; nested bare selector `ARGS_NAMES:grove.plum` `hit=0`, lowercase and uppercase prefixed selectors `hit=1`; aggregate nested ARGS value `hit=1`, bare nested value selector `ARGS:grove.plum` `hit=0`. Thus prior report incorrectly described unprefixed aggregate names as hits and falsely identified a Rust/native difference. JSON argument names exposed in this fixture are `json.fruit` and `json.grove.plum`; both named prefixed selectors match. Rust public-API regression `cargo test -p modsec --test request_count arguments::args_names_json_probe --locked` passes, asserting matching prefixed selection. Also `cargo test -p modsec --test request_body_contracts --locked` passes (47 tests).

The requested full paired boundary/error matrix (arrays, duplicate names, multiple nesting, non-JSON, absent field, empty body) was not completed. These runs do not support conclusions for those inputs; this record remains limited to top-level/nested scalar keys and the listed positive/negative selector cases. Native probe output was printed above in the terminal session; no raw-output artifact was saved. Do not treat this as closing any broader JSON argument gap.

## Limits

This is a narrow public-API comparison for one query name/value, one top-level JSON key and one nested JSON scalar. It does not establish behavior for arrays, duplicate/empty keys, arbitrary nesting, malformed JSON, or all selector spellings. Preserve the gap as open until the native selector behavior and any compatible Rust resolution are independently confirmed. The current observations do establish a Rust/native difference for the tested JSON named selector cases, with native aggregate controls and a successful Rust named-selector result.

## Reconciliation: tested scalar selectors (2026-12-18)

**Status correction:** The fresh paired evidence above establishes no Rust/native difference for the tested top-level and nested scalar `ARGS_NAMES` selectors. Native aggregate names are `json.fruit` and `json.grove.plum`; the corresponding prefixed named selectors match, and the bare selectors do not. The Rust public-API regression matches the prefixed selectors. This supersedes the earlier paragraphs in this record that characterize those selector results as a difference, including the earlier “Limits” sentence claiming a current difference. Historical outputs remain as historical observations, not current conclusions.

The fresh native command and summarized raw outcomes are recorded above; Rust command: `cargo test -p modsec --test request_count arguments::args_names_json_probe --locked` (passed). Additional Rust body contract check: `cargo test -p modsec --test request_body_contracts --locked` (47 passed). The evidence available in this record preserves native output as text, not a separate raw-output artifact.

Limits remain explicit: no fresh paired tests for arrays, duplicate JSON names, deeper nesting beyond `grove.plum`, non-JSON content, missing body field, or empty body. No conclusion is made for those cases or for broader JSON compatibility.
