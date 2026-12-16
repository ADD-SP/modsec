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

For a standalone keyed response-header selector, apply the successful candidate contexts to ordinary TX assignments in reverse candidate order, matching the measured native order. This does not reverse operator traversal, truth, or the retained singular match context. Ordinary unkeyed response assignment behavior remains forward-order and its existing two/three-candidate regression remains in the same test target. The permanent test checks the duplicate count, full trace, final label, and a phase-5 reader of that label.

Reproduce the engine regression with:

```sh
cargo test --locked -p modsec --test response_header_candidate_setvar
```

The paired original reproduction commands and exact source versions are in PR #795 comment 7757841308. The comparison is a synthetic local conformance check, not a claim of broad ordering compatibility. Unique, miss, transform, fresh-transaction, chain, and keyed request controls are outside the new Rust regression's current assertions and remain bounded by the public reproduction's reported controls.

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
