# RESPONSE-KEYED-CANDIDATE-TX-002 — keyed response assignment order

## Status and scope

Confirmed first-phase response-value semantic difference; targeted correction and permanent Rust regression added in T-1532. This record concerns only `RESPONSE_HEADERS:<key>` ordinary TX effects for duplicate matching fields. It does not close the separate interleaved-group ordering observation (Open A) from public PR #795 comment 7757841308.

## Physical counterexample and comparison

The original public paired reproduction is PR #795 comment 7757841308. Its `keyed-response.conf` and `cases.tsv` were used by both clients from the same physical paths, with matching synthetic response header inputs and no network traffic. The clients were a Rust consumer of the public `Engine`/transaction API and C++17 using the unmodified locally installed ModSecurity v3.0.17 public API. Environment checks, source and fixture hashes, build commands, phase calls, complete outputs, baseline endpoint and versions are recorded in that comment. The original observation was independently preserved here as follows:

| Input | Rust at pre-fix endpoint | Original v3.0.17 | Meaning |
|---|---|---|---|
| `X-Basket=plum;x-bASKET=plum`, keyed selector `RESPONSE_HEADERS:X-Basket` | hits 2; trace `seed/RESPONSE_HEADERS:X-Basket/RESPONSE_HEADERS:x-bASKET`; final label `RESPONSE_HEADERS:x-bASKET` | hits 2; trace `seed/RESPONSE_HEADERS:x-bASKET/RESPONSE_HEADERS:X-Basket`; final label `RESPONSE_HEADERS:X-Basket` | Candidate count agrees; successive `setvar` macro effects differ in order and remain observable to later TX reads. |
| reverse header order | final label `RESPONSE_HEADERS:X-Basket` | final label `RESPONSE_HEADERS:x-bASKET` | Both reverse relative to their own prior final label; disagreement persists. |

At the integrated #795 endpoint, the same reproduction still yielded count 2 but Rust retained the opposite TX trace/final label. The prior baseline endpoint had count 1, so the present correction must preserve #795 multiplicity while changing assignment-effect order. The byte-for-byte inputs, full source clients, exact native/Rust results, and command/environment details remain attached to that public comment; this summary does not assert behavior outside those measured inputs.

## Correction and regression

For a standalone keyed response-header selector, apply successful candidate contexts to ordinary TX assignments in reverse per-key candidate order, matching measured native replay. Separately, for a keyed multi-selector `RESPONSE_HEADERS` rule, the direct rule-event `MATCHED_VAR(_NAME)` context is the first successful candidate of the final declared selector; it is not the final TX replay context. The permanent regression asserts both independently, for both physical header orientations and selector orders, as well as count, full trace, final TX label/value, and a later phase-5 reader. Ordinary unkeyed response assignment behavior remains forward-order and its existing regression remains unchanged.

The checked-in paired fixture uses the same four physical headers for both selector orders; `R` is the reverse physical sequence, not a reversed selector list:

| Selectors | Physical input | Trace suffix after `seed/` | Final TX label/value |
|---|---|---|---|
| Basket\|Peach | `X-Basket=plum; x-bASKET=plum; X-Peach=pear; x-pEACH=pear` | `x-bASKET/X-Basket/x-pEACH/X-Peach` | `X-Peach/pear` |
| Basket\|Peach | reverse of above | `X-Basket/x-bASKET/X-Peach/x-pEACH` | `x-pEACH/pear` |
| Peach\|Basket | same forward physical input | `x-pEACH/X-Peach/x-bASKET/X-Basket` | `X-Basket/plum` |
| Peach\|Basket | reverse of above | `X-Peach/x-pEACH/X-Basket/x-bASKET` | `x-bASKET/plum` |

Each row produces four hits and the phase-5 reader observes the same final TX label/value. Both transforms (`t:none`, `t:lowercase`) were measured with matching results.

Reproduce the engine regression with:

```sh
cargo test --locked -p modsec --test keyed_response_replay
```

The paired original reproduction commands and exact source versions are in PR #795 comment 7757841308. The comparison is a synthetic local conformance check, not a claim of broad ordering compatibility. On exact endpoint `d8d33795eb8e5fdb228d5fcd3d9a5e32c854ee2d`, the author-side paired public-API Rust client was explicitly linked to a fresh locked build and compared with the unmodified local ModSecurity v3.0.17 C++17 client. Across 48 transactions in eight accepted configurations (Basket-only, Peach-only, Basket|Peach, Peach|Basket; `t:none`/`t:lowercase`) and pair, reversed physical input, unique, miss, fresh and transform cases, all 48 direct rule-event message/logdata associations, phase-3 TX summaries, phase-5 later TX label/value readers, hit counts and count-reader messages agreed; complete message sequences agreed 48/48. Relative to the reliable exact-`8ca5d540dd1ebc49a50ff3388eab764801820fed` control, TX behavior was unchanged in all 48 cases and exactly the 20 previous direct-context mismatches changed, yielding 48/48 agreement (the other 28 remained unchanged). Do not use withdrawn shared-target attribution or claim broader compatibility. The subsequent `fb58ad6df93abacb73d2cc2aad9d731594b04caa` changes only the permanent test oracle: it distinguishes selector order from physical input order and aligns expected traces with the checked-in native fixtures; no production code or dependency changed. Its focused regression and full workspace checks are recorded on PR #808. The current focused Rust regression checks both selector orders and physical orientations; it does not assert every one of the 48 paired cases. No claim is made for interleaved unrelated groups or broader order semantics. Full paired sources, configurations, inputs, raw outcomes, matrix, command/environment provenance and endpoint-link evidence are retained in report `5fb4dcc9-78f6-4bd0-86e7-0c5f0b616d03` and bundle `590d4a7f-811d-4315-a37a-3e2b540df083` (SHA-256 `fccb60500e69a9b0c2e1f34ba4b9c69d1bb6e330594d21e81faceeca99569cb3`). That client used `g++ -std=c++17 ... $(pkg-config --cflags --libs modsecurity)` against locally verified v3.0.17 and a Rust public-API client explicitly linked to the pinned build; evidence is author-side, not independent review.

## Retained paired reproduction

The C++17 public-API client and physical fixtures are `RESPONSE-KEYED-CANDIDATE-TX-002-native.cpp`, `RESPONSE-KEYED-CANDIDATE-TX-002-keyed.conf`, and `RESPONSE-KEYED-CANDIDATE-TX-002-cases.tsv`. The lowercase variant is `RESPONSE-KEYED-CANDIDATE-TX-002-keyed-lower.conf`. From the repository root:

```sh
g++ -std=c++17 verification/gaps/RESPONSE-KEYED-CANDIDATE-TX-002-native.cpp -o /tmp/native795 $(pkg-config --cflags --libs modsecurity)
/tmp/native795 verification/gaps/RESPONSE-KEYED-CANDIDATE-TX-002-keyed.conf verification/gaps/RESPONSE-KEYED-CANDIDATE-TX-002-cases.tsv
cargo run --locked -p modsec --example probe795 -- verification/gaps/RESPONSE-KEYED-CANDIDATE-TX-002-keyed.conf verification/gaps/RESPONSE-KEYED-CANDIDATE-TX-002-cases.tsv
/tmp/native795 verification/gaps/RESPONSE-KEYED-CANDIDATE-TX-002-keyed-lower.conf verification/gaps/RESPONSE-KEYED-CANDIDATE-TX-002-cases.tsv
cargo run --locked -p modsec --example probe795 -- verification/gaps/RESPONSE-KEYED-CANDIDATE-TX-002-keyed-lower.conf verification/gaps/RESPONSE-KEYED-CANDIDATE-TX-002-cases.tsv
```

Both clients accepted both configurations and agreed across the shared cases. For the pair, both reported `seed/RESPONSE_HEADERS:x-bASKET/RESPONSE_HEADERS:X-Basket` and final label `RESPONSE_HEADERS:X-Basket` under both `t:none` and `t:lowercase`; reversing input reversed the retained label. The original fixture also covers triple, fresh, miss, unique, and mixed-value cases. This is the after-fix measurement; before-fix Rust and native observations are retained in PR #795 comment 7757841308.

## Exact integrated-checkout replay (2026-12-16)

On integrated checkout `6bd596c20f38cf968fd37d814191c10106fb0e36`, the paired Rust matrix client `verification/t1532-keyed-response/rust-matrix-client.rs` was built from source with `cargo build --locked -p modsec --example t1532_pair_tmp` after copying it to `crates/modsec/examples/t1532_pair_tmp.rs`. It ran against the exact checked-in `verification/t1532-keyed-response/native/cases.tsv` and all eight unchanged `.conf` files. A fresh C++17 build of the checked-in `native.cpp` using `pkg-config --cflags --libs modsecurity` reproduced every checked-in native output byte-for-byte; runtime reported ModSecurity v3.0.17. The Rust and native deterministic rule-message sequences then matched for all eight configurations (29 messages/configuration, covering all 48 transactions): direct retained name/value, phase-3 and phase-5 TX trace/label/value, hit count and phase-5 count reader. The same source and physical input were run separately with Basket|Peach and Peach|Basket selectors, each with forward and reversed physical orientation. Thus this replay confirms the distinction at this integrated endpoint; it makes no order claim beyond these fixtures and does not cover Open A. This author-side verification is not independent review.

### Separate direct retained-context observation

At the exact control endpoint `8ca5d540dd1ebc49a50ff3388eab764801820fed`, Designer agent-3716's paired public-client report `cf42615a-0732-40f3-a04e-f3a474634c00` and raw evidence bundle `e6f2580b-8fbb-442b-af18-e834652456a8` report 48 transactions across the same eight configurations. There, phase-3/phase-5 TX summaries, copied labels/values, hit counts and later count readers agree with native 48/48, but direct retained candidate message/data agree only 28/48 (20/48 differ). For example, Basket|Peach with forward physical input yields native direct `X-Peach/pear` and Rust direct `X-Basket/plum`, while TX trace/final label agree; Peach|Basket yields the opposite direct association. This is a distinct retained direct MATCHED_VAR context observation, not a TX replay discrepancy. The later exact integrated paired replay above reports 48/48 agreement for both direct and TX observations at its own endpoint. Do not conflate endpoints or infer behavior beyond these measured fixtures.
