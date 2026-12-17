# Ordinary label delivery: layered compatibility evidence

[中文](ordinary-delivery-compatibility.zh-CN.md)

This is a documentation-only index of prior independent FAST comparisons with
unmodified ModSecurity v3.0.17, not a new run or proof of general compatibility.
Scope is offline synthetic inert pass/log labels through public APIs. Measured
main revisions below are **not** the current documentation checkout.

## Observable contract within the measured scope

- Successful ordinary interior query `multiMatch` rounds retain/deliver empty
  starter-owned records before parent completion, including when a later gate
  fails. Registration does not change retention. The original prose suggesting
  callback-dependent native retention was contradicted by public observations;
  it is not an engine requirement.
- Terminal positive single named-query members with ordinary TX/capture effects
  commit each successful round before one completed parent: identity gives one
  empty record; changed lowercase rounds give two. Subsequent independent TX
  readback sees 1 or 2 respectively. These are distinct from interior delivery.
- Standalone positive single-selector request `multiMatch` delivery uses the
  commit-time gate, before final ordered log actions. The original `log,nolog`
  case retains/delivers its affirmative label; its non-multiMatch control is
  empty. Rust's legacy `messages()` remains a separate view, not the native
  retained-message oracle. Keep empty records and rule/phase/transaction/order
  associations when comparing callbacks and `retained_messages()`.
- Static ordinary decimal lists use ASCII-space separation and inclusive ranges.
  A horizontal tab is **not** an equivalent separator: a decimal/tab-tail group
  selects its leading decimal only. Thus `948203<TAB>948209` selects 948203,
  whereas the ASCII-space pair selects both. Existing Rust comma support is
  preserved, not claimed native-compatible. Arbitrary whitespace, signs with
  tabs, quoting and other numeric-prefix quirks are not generalized.

## Independent integrated evidence, in layers

Counts are directed comparisons, not random acceptance totals. Each public
receipt links inputs, raw outputs, commands, versions and limits; evidence IDs
below are locators only. No artifacts, historical clients or outputs were opened
or re-executed for this documentation update.

| Public receipt | Measured main | Result and evidence locator |
| --- | --- | --- |
| [#1227 / 7820582525](https://github.com/ADD-SP/modsec/pull/1227#issuecomment-7820582525), T-2556 | `029c38c1a8ea14c5784d2d21f04437e06ff6f96d` | Original interior correction confirmed; 58 paired runs: 28 equal / 30 different. Terminal cases 1–2 and standalone case 3 discovered, not passed. `cac7028b-786f-4301-b053-de495010e950` |
| [#1231 / 7821046088](https://github.com/ADD-SP/modsec/pull/1231#issuecomment-7821046088) | `cd9d479feb2ea2ac08109d537347b224831c03c9` | Cases 1–2 fixed in finite terminal scope; 78/78 paired runs agree. Standalone case 3 excluded. `f3d3a3b9-ed44-4aa9-b020-83aa71ee9973` |
| [#1232 / 7821870830](https://github.com/ADD-SP/modsec/pull/1232#issuecomment-7821870830) | `5590e8479c82f6a1d4ad59ac2207a97659e7f812` | 108/108 paired executions agree; case 3, terminal/interior controls and ordinary text-form-name composition. Supplies previously missing finite combined evidence, not broader multipart parity. Sources: `100fac1b-ea77-4fce-bc31-0b3d72b6fbbc`; native stdout/stderr: `8f4353ba-f771-40c5-af59-b9f041c52a57`, `81be5c92-c1e8-4ff4-9fd1-130df09c9c21`; Rust outputs: `92620fb0-6d18-4c06-af08-2d8528f53560` |
| [#1237 / 7821584965](https://github.com/ADD-SP/modsec/pull/1237#issuecomment-7821584965) | `c36e0e3a7d6680c9916d214c05e79e151212fe69` | 20/22 directed inputs agree: 19 accepted / 57 paired transactions and one rejected word. Two tab differences remain; ASCII-space result is not invalidated. `e528683a-ce43-4c75-9f13-d848380f0544` |
| [#1238 / 7822172594](https://github.com/ADD-SP/modsec/pull/1238#issuecomment-7822172594) | `af6084db04dd8a4809cf3bb1a37efcb05dbb95c2` | 24/24 directed groups agree: 23 accepted / 69 paired transactions and one rejected number. Original tab reduction retains mint, with actual ordered label delivery/isolation. `05e2481b-3ac4-4fa8-b314-244a0dae984e` |

## Gap disposition and limits

Merged fixes, independent integrated receipts and permanent grouped regressions
are indexed in the original records. Close only their recorded finite scope:
[interior structured channel](../verification/gaps/INTERIOR-STRUCTURED-CALLBACK-2541.md),
[terminal extension](../verification/gaps/TERMINAL-QUERY-ROUNDS-2559.md),
[standalone delivery](../verification/gaps/STANDALONE-MULTIMATCH-DELIVERY-001.md),
[ASCII-space lists](../verification/gaps/STATIC-ID-LIST-001.md) and
[decimal tab tails](../verification/gaps/STATIC-ID-TAB-001.md).
The broader [interior scheduling record](../verification/gaps/INTERIOR-MULTIMATCH-001.md)
stays open with its earlier distinctions/limits; these receipts do not enumerate
every earlier member/effect variant. Historical author-time pending statements
remain as history, superseded only by the appended scoped dispositions.

No blanket claim covers explicit member metadata, audit-only chains, rendered or
file audit/debug logs, arbitrary action/selector families, response behavior,
optional-component matrices or general grammar parity. The finite composed
text-form-name observation does not close unrelated name-projection gaps.
No behavior, API/Rustdoc, dependency, configuration, tool, test or assertion is
changed here. No direct or indirectly affected §6.4 unsafe/FFI object is identified
by this documentation-only delta; this is not Safety evidence or a substitute.
