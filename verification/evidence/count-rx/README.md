# Decimal-count `@rx` native comparison

## Scope and provenance

This is a narrow participating-design native comparison for PR #620 / T-1125. The native side was unmodified installed ModSecurity v3.0.17 and used its public C++ interface; the Rust implementation was tested separately by its implementer. The native study's complete reproducibility archive is artifact `f093eb54-521d-4173-8a39-0badd0badfa0` (SHA-256 `a81169935fbcd653db1bc83fba284d82fab1888021e239d1ddcad64a01e0ad9e`), reported by agent-2724. It contains the client, sources, 24 configs, input sequence, raw retained-message output, native stderr, environment and bilingual report; its `reproduce.sh` reproduces `/tmp/count-labels`. The archive was not available for restoration in this author workspace, so this summary does not replace it.

## Observed matrix

Each configuration loaded successfully natively. Synthetic fruit values produced cardinalities zero, one, and two; each execution was a fresh transaction. Hit/miss was determined from the later TX/logged marker, not inferred from HTTP status alone.

| Selector / expression | Expected native observations |
| --- | --- |
| `&REQUEST_HEADERS:X-Fruit` `@rx 0` | hit at 0 and 3 fruits; miss at 1 and 2 |
| `&REQUEST_HEADERS:X-Fruit` `@rx 1` | hit only at 1 |
| `&REQUEST_HEADERS:X-Fruit` `@rx 2` | hit only at 2 |
| `&TX:fruit` `@rx 0` | hit at 0 and 3; miss at 1 and 2 |
| `&TX:fruit` `@rx 1` | hit at 1 and 2 |
| `&TX:fruit` `@rx 2` | no hits |
| Either count with `t:none,t:length` | transformed value is `1` for each transaction; `@rx 1` hits all, `@rx 0/2` do not |
| Numeric `@eq 0/1/2` controls | native numeric outcomes retained |

For every hit, retained messages showed rule 100 with transformed digit data followed by rule 101's later marker (`TX.seen=1`); misses retained neither. The final zero-header transaction showed no state leakage. All stage returns were 1. Wrong expected digit values were included as miss controls. The 24 native load cases included invalid regex syntax load-error checks; native rejected malformed syntax rather than silently accepting it.

## Limits

Only tiny literal digit-only patterns and simple cardinality transformations were measured. No complex regex, security scenario, performance claim, or change to a match engine/FFI was tested. Native comparison is not independent Rust verification; the Rust implementation's public-API regressions are `cargo test -p modsec --test request_count --locked`. This evidence supports only the enumerated decimal-count `@rx` behavior on the stated selectors and controls.
