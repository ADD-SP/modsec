# Recommended CRS response-body effects (T-2912)

## Design and boundary

This is a bounded, local public-API observation probe, **not a compatibility verdict or an official-test adapter**. No production engine code changes. It complements #1404's startup receipts with actual response submission and phases 1–5 on fresh ordinary GET transactions. It does not duplicate request Reject work. The baseline includes the unchanged v3.0.17 recommended configuration, unchanged CRS v4.31.0 setup example, and all 27 sorted rule files, followed by exactly these existing startup overrides:

```apache
SecRuleEngine On
SecRequestBodyAccess On
SecResponseBodyAccess On
SecRequestBodyLimit 13107200
SecRequestBodyNoFilesLimit 131072
```

The bytes/order match T-2898's recommended profile definition (checkout `faa99e12cc9d4b78509db6df3059eac04251fa4f`). Other named configurations append explicit **synthetic controls**; they are not the baseline. Source/data/unicode-map hashes are recorded before and checked after execution. No upstream files are edited. Includes use the public file loaders; no flattened or substituted rules. Native reports 861 loaded rules for each configuration. Rust's example builds only against the native Rust engine, not libmodsecurity.

Inputs are tab-separated transaction name, response Content-Type (`-` means omitted), and generated body length. The clients generate identical deterministic bytes: repeated `pear ` for plain/missing MIME, `<p>pear</p>` for HTML, `<fruit>pear</fruit>` for XML, and `{"fruit":"pear"}` for JSON, truncated to the requested length. Checked small HTML/XML/JSON inputs are complete ordinary documents. No external traffic. Request URI `/fruit`, method GET, Host `fruit.invalid`, User-Agent `Local compatibility check`, Accept `*/*`, no request body, response status 200. One loaded ruleset is reused for each control; every row creates a new transaction.

## Reproduce

In the supplied image, from repository root, inheriting Cargo settings:

```sh
export CARGO_NET_OFFLINE=true
cargo build --locked --release -p modsec --example crs_body_effects
c++ -std=c++17 -Wall -Wextra -Werror verification/crs-body-effects/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/crs-body-native
python3 -m unittest discover -s verification/crs-body-effects -v
python3 verification/crs-body-effects/check_clients.py \
  --rust target/release/examples/crs_body_effects --native /tmp/crs-body-native
python3 verification/crs-body-effects/run.py /tmp/crs-body-results --large \
  --rust target/release/examples/crs_body_effects --native /tmp/crs-body-native
```

The output directory must not exist. Small fixtures run for every control; only baseline adds 524288/524289-byte text/plain bodies. The bound is enforced by both clients. `run.py` preserves raw stdout/stderr, profile bytes, TSV inputs, binary hashes, versions, source hashes and a strict differences list. It exits successfully after complete observation **even when differences exist**. It never treats those differences as compatible. The parser checks completeness/duplicates/invalid records; its tests preserve absent versus empty and deliberately detect unequal observations. `check_clients.py` actually executes both clients against a known 8-byte partial limit and four fault inputs per client (bad framing, oversized/nonnumeric length, missing profile).

## Executed results

Code revision `f103cfbaaf369ddd2b9cf0aa242451afa7e4e74c`, base `e004aee19701ef9de863d23c588474fc4e8ffa43`; Rust 1.100.1, Cargo 1.100.1, unchanged installed ModSecurity 3.0.17. Original source tar SHA-256 was verified against the mission pin. Metadata and full source hashes are under `evidence/`; `evidence/raw.tar.gz` permanently preserves all profile/input/raw output pairs (no executables). **102 paired ordinary transactions**, ten profiles (12 baseline, nine controls × 10). These are not random or acceptance counts.

| Profile | Effective observed effect (both sides except raw API distinctions below) | Raw differing records |
| --- | --- | ---: |
| baseline | Access On, limit 524288; plain/HTML/XML and parameterized plain inspected; JSON/missing MIME excluded; size 524288 retained, 524289 truncated to 524288 | 3 |
| access-off | Final access Off; no inspection body visible | 17 |
| access-final-on | Off then On restores baseline inspection | 3 |
| limit-partial | Limit 8; selected bodies truncated at 8; exact-boundary 8 retained | 3 |
| limit-final | Limit 8 then 12: final 12 governs | 3 |
| mime-add-json | Additive MIME setting enables JSON without losing original text types | 2 |
| mime-clear | Clear disables inspection for these inputs | 19 |
| mime-clear-add | Clear then text/plain still leaves inspection disabled in native; Rust follows this existing behavior | 10 |
| response-reject | Limit 8 + Reject returns immediate 403 for selected oversize bodies, zero retained view | 9 |
| action-final-partial | Reject then ProcessPartial returns no immediate intervention, selected body truncated | 3 |

All phase-return booleans are true, outbound anomaly scores are `0`, and no rule messages occur in these ordinary inputs. This proves neither rule-match coverage nor full logs. The response Reject control is not legacy request Reject. No production omission was established in the tested effective-setting behavior.

**Do not equate the following APIs.** Raw differences are intentionally retained, not normalized:

* Native `m_variableResponseBody.resolveFirst()` is absent for uninspected/empty bodies; Rust `readback(RESPONSE_BODY)` returns present-empty, following its documented late-phase readback contract. Baseline's three differences are empty plain, excluded JSON, and missing MIME. Direct rule-selector existence/macro behavior is not established by this probe.
* Native `getResponseBodyLength()` measures its host buffer, while Rust submission `retained_len` measures the engine inspection view. With access Off, native retains seven nonempty MIME-selected bodies while Rust reports zero; with MIME clear alone native buffers all nine nonempty bodies while Rust reports zero. This is a real raw API difference, not evidence that rules inspect those bytes. Original Rust `response_body()` remains the borrowed supplied bytes by contract; the probe does not report that getter.
* Clear then add retains native buffer bytes but leaves native RESPONSE_BODY absent. This surprising existing behavior is preserved, not “corrected” using a documentation assumption.

Remaining work is tracked as **CRS-BODY-EFFECTS-2912** (open): characterize direct selector/readback equivalence separately, host retention contracts and all untested request limits/actions, streaming/chunk schedules, mode interactions, MIME variants, full logs and disruptive rule effects. Do not close the broader effective-profile gap or claim §2.2 complete from this report.

## Checks and immutable evidence

Job `job-0000000000005044` completed successfully on the code revision above, offline/locked with inherited flags. Build: release example and C++ client passed. Tests: affected `early_response_headers` 90/90 and §2.1-containing `phase1` 131/131; Python parser 3/3, actual-client known-answer/fault executions, all 102 paired observations. Clippy: `cargo clippy --locked -p modsec --example crs_body_effects -- -D warnings` passed. Formatting: `cargo +nightly fmt --all -- --check` passed. Coverage: `cargo llvm-cov --locked -p modsec --test early_response_headers --test phase1 --summary-only` passed; limited-suite total line coverage 44.33%, not whole-project coverage or acceptance.

* Full raw results/checks archive artifact: `fd800d5b-6a5f-4294-9146-2bb735e493a4`, SHA-256 `2d0b99083584d634faa5c92e3eb976ca51e8db185becd421d49c82eb8d7f8298`.
* Check log artifact: `115fdfe6-7311-4756-8519-aee7f2b5531f`.
* Clean base-image container, no preheat/shared sccache: offline locked `cargo build --locked -p modsec --example crs_body_effects` passed. Initial offline attempt failed because base-image Cargo index lacked json-event-parser; copied the existing workspace registry cache into the clean container, then rebuilt without network or target artifacts. Log artifact `aa751582-b7d8-411e-ac07-58e61e6d64cb`, SHA-256 `67b5542b5dd85852c7458b70c2095568b51b8ad948f3d1e26107bf85dc1eaf7d`.

No dependencies or lockfile changes; §6.2 adds no versions. No new/modified Rust unsafe or FFI contracts. New safe client indirectly exercises existing loader/evaluation paths including `modsec::detector::{detect_sqli,detect_xss}` / their C bridge and safe PCRE2 dependency calls; independent Safety review must determine actual per-object scope. No safety proof is claimed. The C++ observation client calls the pristine public native API and is not production engine FFI. No workspace-wide test claim; impact is confined to the new example and observation tools. Earlier debug exploration was incomplete and is not included in the executed count.
