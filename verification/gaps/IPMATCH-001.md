# IPMATCH-001: `@ipMatch` rejected for a named request-header selector

- Category: functional gap (operator dispatch); status: fixed in this branch, pending independent confirmation on mainline.
- Scope: `@ipMatch` with a single `REQUEST_HEADERS:<name>` selector, including repeated header values. This does not establish general collection-variable compatibility.
- Discovery: main `94abe297ec679fcc8b080c35658fb7e9c3285b3d`; public PR #112 comment 7708530310; archived paired-run artifact `f185cb41-8c2d-4fce-875f-7748e85714e6` (SHA-256 `33c852b07391dbcf5a0876fea6952c57932e1e1eb6de454301c34d9c734dba86`).

## Original input and observations

Exact rule input (header.conf):

```apache
SecRuleEngine On
SecRule REQUEST_HEADERS:X-Synthetic-Address "@ipMatch 192.0.2.0/24" "id:81105,phase:1,deny,status:418"
```

Public-run cases and original reported observations:

| Header | Native v3.0.17 | Rust at comparison main |
|---|---|---|
| `X-Synthetic-Address: 192.0.2.44` | load succeeds; request-header phase returns 1, intervention yes, status 418 | load error at line 2: `unsupported operator for collection variable` |
| `X-Synthetic-Address: 192.0.2.45` | load succeeds; request-header phase returns 1, intervention yes, status 418 | same load error |
| header absent | load succeeds; phase returns 1, no intervention | same load error |

Both addresses are in the documentation prefix `192.0.2.0/24`. The original public run described `.45` as a miss, although it is mathematically within the configured `/24` and native reported intervention; preserve this surprising observation rather than reinterpret it. Public comment records the outcome but not the underlying per-value diagnostic.

## Reproduction

Public report's commands at repository root, comparison checkout `94abe297ec679fcc8b080c35658fb7e9c3285b3d`:

```sh
./verification/compare-112/build.sh && ./verification/compare-112/run.sh
./verification/compare-112/run-rust.sh
```

Native harness used public v3.0.17 APIs, `RulesSet::loadFromUri`, local synthetic connection, `processURI("/synthetic","GET","1.1")`, then one request-header phase. The exact harness, configuration, and raw outputs are retained in the linked artifact. No external traffic was used.

## Minimal current regression

`crates/modsec/tests/request_variable_rules.rs::ipmatch_named_header_selector_uses_compiled_matcher_for_each_value` exercises real `Engine::load` and transaction execution using `X-Synthetic-Address`. It checks `.44` and `.45` as positive members of `/24`, a true miss `198.51.100.8` from a different documentation prefix, absent header, multiple values (one miss, one member), and typed load error for invalid address `192.0.2.256`.

```sh
cargo test -p modsec --test request_variable_rules --locked
```

Implementation change allows the already compiled `MethodOperator::IpMatch` in canonical collection-variable validation/dispatch. Existing target-exclusion, flow, macro, operator, and validator logic was not changed. Original report's `.45` observation remains documented above; the regression uses the correct CIDR interpretation and a distinct-prefix true miss.

## Status and limits

Focused regression passes locally. Independent confirmation on a fixed mainline integration is pending; do not close until that evidence and the preserved cases are independently checked. Findings do not imply a general TX, CIDR, or full compatibility result. All test addresses and headers are synthetic, local documentation-range data.
