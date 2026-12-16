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

Reproduce the engine regression with:

```sh
cargo test --locked -p modsec --test keyed_response_replay
```

The paired original reproduction commands and exact source versions are in PR #795 comment 7757841308. The comparison is a synthetic local conformance check, not a claim of broad ordering compatibility. The author-side paired comparison against the original public v3.0.17 client at exact endpoint `8ca5d540dd1ebc49a50ff3388eab764801820fed` covers 48 transactions across eight accepted configurations (Basket-only, Peach-only, both selector orders; `t:none`/`t:lowercase`) and pair, reversed physical input, unique, miss, fresh, and transform cases. On that endpoint, before this direct-context correction, all 48 phase-3/phase-5 TX summaries, hit counts and later count readers agreed; complete retained `msg`/`logdata` candidate sequences agreed in 28/48, and the singular direct candidate association agreed in 28/48. This evidence isolates the remaining direct-context discrepancy from already-correct TX replay. The current focused Rust regression checks both selector orders and both physical orientations; it does not assert every one of the 48 paired cases. No claim is made for interleaved unrelated groups or broader order semantics. The complete author-side source/client, configs, raw before/after/native output, 48-row matrix and command/environment provenance are retained in Swarm evidence bundle `9140c1fc-b3a4-4a7e-9d64-cd78cc7bc938` (SHA-256 `c6f48b9c677c824fdfd949e0fb274428a58e8f7d7757fd3502436d112f24d263`) and report `cf42615a-0732-40f3-a04e-f3a474634c00`; these are participating-author measurements, not independent review. The bundle's paired native client uses `g++ -std=c++17 ... $(pkg-config --cflags --libs modsecurity)` against the locally verified unmodified v3.0.17; its Rust public-API consumer is `evidence/t1532_pair.rs`.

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
