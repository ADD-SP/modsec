# ARGS_COMBINED_SIZE matched-value text: ARGS-COMBINED-SIZE-MATCHED-001

- Status: targeted paired reproduction and Rust fix implemented; broader compatibility gap remains open.
- Scope: ordinary URL query and `application/x-www-form-urlencoded` form values, phase 2, `ARGS_COMBINED_SIZE`, `MATCHED_VAR`/`logdata`, and later exact-string consumers. Synthetic `fruit=pear` only. No XML client replay, body-policy change, query-source change, collection lifecycle/count change, logging-query change, external traffic, or security payload.
- Original trigger retained: public issue/comment #706/#7752729540 on `646215f` reported XML `OnlyArgs` apple logdata `19.000000` vs `19`. Original evidence remains at `verification/gaps/xml-args-stage-fixtures/xml-OnlyArgs.raw.txt`, `xml-OnlyArgs.reproduced.txt`, `xml-OnlyArgs.conf`, and `xml-OnlyArgs.body`; phase-two rule 118720 and later rules 118820/119020 are the original references. They were not replayed or copied into this paired query/form client. XML/body policy/name metadata work in T1335 and T1331 logging-query access are independent and unchanged.

## Paired minimal clients and observations

Both clients use the exact common rules in `ARGS-COMBINED-SIZE-MATCHED-001.conf`; their distinct harnesses are `ARGS-COMBINED-SIZE-MATCHED-001-native.cpp` and `crates/modsec/tests/setvar_argument_macros.rs::combined_size_matched_macro_text_reaches_phase_two_consumers`. Both run five separate fresh transactions: no arguments `/fruit`, empty query `/fruit?`, present empty-name/value `/fruit?=`, query `/fruit?fruit=pear` with empty body, and ordinary form `/fruit` with body `fruit=pear`. POST, HTTP/1.1, URL-encoded content type, content length, request-header phase, body append (including empty append), and explicit body/phase-two processing are used in the native client. The Rust client explicitly processes request headers and request body. No query-plus-form case is substituted for these source controls.

With unmodified v3.0.17, the shared config loads 11 rules; every fixture returns 1 at URI, headers, body append, and body phase. For no arguments and empty query, messages are `933600,933605`: marker data is `size=` and numeric-zero MATCHED_VAR data is empty. They do not match either exact zero spelling. A present `?=` argument instead produces `933600,933605,933611`, with `size=0.000000` and numeric/exact-fixed data `0.000000`; the exact integer-zero rule 933612 does not match. For query and ordinary form `fruit=pear`, message order is `933600,933601,933602,933603,933606,933607`. Native public `m_rulesMessages` data bytes for phase marker 933600 are ASCII `size=9.000000`; positive target, later numeric consumer, later TX exact-text consumer, numeric `@eq 9`, and direct exact-text consumer data bytes are ASCII `9.000000` (hex `392e303030303030`). Exact `@streq 9` consumers 933604 and 933608 do not fire. The Rust API `messages()` has the same per-fixture ordered IDs and exact logdata strings after the fix; the permanent test asserts all five fixture outcomes.

The discriminating pre-fix Rust run on the same rules and inputs instead reported `933608` (direct `@streq 9`) and omitted `933607` (direct `@streq 9.000000`), despite logging `MATCHED_VAR` as `9.000000`; the TX saved macro itself was `9.000000`. This proves an actual later-rule matched-value distinction, not merely a logger's numeric spelling. The rule's public MATCHED_VAR context had been projected for macro expansion but the direct string comparison still received integer bytes. The fix projects only nonempty all-ASCII-digit `ARGS_COMBINED_SIZE` candidate bytes to the observed `.000000` spelling before rule transformations/comparison. It does not alter the source value, size arithmetic, typed numeric operator semantics, other numeric variables, or empty/missing values. Existing numeric `@eq 9` and nonzero macro assignment regressions continue passing. Exact text is established by independent string comparisons, not inferred from numeric equality.

Zero/missing controls are also in the common paired client: no arguments/empty query remain empty text and match numeric `@eq 0`, while the URI `?=` zero-byte argument is textual `0.000000` and matches exact-fixed but not exact-integer text. The previous Rust setvar regression `combined_size_zero_assignment_has_a_framed_public_value_and_later_control` separately asserts a host-supplied empty-name/empty-value argument macro assignment remains present `Some(empty)` rather than missing or ASCII zero, and does not match `@streq 0`; this remains unchanged because paired native evidence is for a parsed URI query, not that host-supplied representation. Numeric zero matching does not imply a text spelling for an empty scalar. Typed numeric getters were not introduced or rewritten; numeric `@eq` remains explicitly covered by the paired common client.

## Reproduction and provenance

Native, from repository root with installed ModSecurity v3.0.17:

```sh
g++ -std=c++17 -Wall -Wextra -Werror verification/gaps/ARGS-COMBINED-SIZE-MATCHED-001-native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/args-combined-native
/tmp/args-combined-native "$PWD/verification/gaps/ARGS-COMBINED-SIZE-MATCHED-001.conf"
```

Rust paired client:

```sh
cargo test -p modsec --test setvar_argument_macros combined_size_matched_macro_text_reaches_phase_two_consumers --locked -- --nocapture
```

Raw outputs are `ARGS-COMBINED-SIZE-MATCHED-001-native.raw.txt` (public message bytes hex-encoded) and `ARGS-COMBINED-SIZE-MATCHED-001-rust.raw.txt` (public Rust rule messages and logdata). Native source/library identity: `pkg-config --modversion modsecurity` = `3.0.17`; runtime `ModSecurity v3.0.17 (Linux)`; official source archive SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`; G++ 14.2.0; Debian 13.8. No reference-source patches or instrumentation. The native header's server-log callback warning is captured separately on stderr; public `m_rulesMessages` are the measured oracle. No dependencies changed.

The common config and two separately implemented clients are the minimal paired evidence, not the earlier setvar-RHS probes. The RHS tests do not establish matched target text. The old failed experiment had no retained executable/raw evidence and cannot be restored; this fresh exact-string discriminator supersedes it. Native design measurement is participating evidence, not independent verification or §5.5 closure. This finite ASCII query/form pair does not cover percent encoding, arbitrary numeric variables, transformations beyond `t:none`, empty/missing pairing, large sizes, other processors, XML/JSON, response/logging phases, or all typed getter APIs. Preserve the original Gap until independent verification and broader scope are complete.
