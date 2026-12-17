# REQUEST_PROTOCOL scalar count (T-2042)

**Status:** implementation and bounded native post-change observation captured; full paired before/after evidence is incomplete. This record is deliberately limited to ordinary synthetic label rules.

The source-built before observation is the assigned baseline `918088f8155815271e8245f2bfa8baea46caadc1`: `compile.rs` admits `REQUEST_PROTOCOL` as a scalar selector but does not list it among count families, so `&REQUEST_PROTOCOL` reaches the unsupported-count-target rejection. This is also the missing-family condition documented by public PR #992's exact integrated-main comment 7790798107. The original public counterexample from that comment was read in full (HEAD `/fruit/quince?label=yellow`, version 1.0, IDs 204399/204398); native accepted and matched the `@eq 1` positive but not the `@eq 0` negative, while Rust rejected both. It was not presented as a new execution here.

The change adds this scalar to the existing plain-string count family and count-selector admission lists; evaluation still uses the generic `RequestCount` machinery. No selector outside REQUEST_PROTOCOL is changed. Keyed/dotted protocol counts remain rejected. Regression lives in the existing shared `request_count` binary and checks positive/negative cardinality, phases 1/2/5, fresh repeated transactions, logdata `MATCHED_VAR`, later TX witness, ordinary `REQUEST_PROTOCOL` readback and malformed keyed forms. The public API can express absent protocol; test verifies its readback is absent, but does not claim native parity for absent protocol.

## Reproduction files

`REQUEST-PROTOCOL-COUNT-001/rules.conf` and `native.cpp` are the shared physical input and source consumer. Environment observed: `pkg-config --modversion modsecurity` => `3.0.17`; `c++ --version` => Debian 14.2.0. Native source compile command:

```sh
c++ -std=c++17 verification/gaps/REQUEST-PROTOCOL-COUNT-001/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/protocol_count_native
/tmp/protocol_count_native verification/gaps/REQUEST-PROTOCOL-COUNT-001/rules.conf
```

The source-built client accepts five rules (`load_return=5`, empty parser error) and completes two fresh transactions. The captured ordered native logs contain IDs 204399, 204400, and 204402, each twice, with data `1`; IDs 204398 (`@eq 0`) and 204401 (`@eq 2`) do not log. Thus the native client does provide a valid post-change observation for this shared five-rule fixture; the earlier interpretation of `load_return=5` as five load errors was incorrect. The Rust test separately exercises the same fruit URI/version and positive/negative count, phases 1/2/5, repeated transactions, TX witness, and absent protocol, but it is not yet a source-built paired before/after run using identical rule bytes and inputs. Exact original comment 7790798107 supplies the before-change Rust rejection and native match for IDs 204399/204398. Full paired raw before/after comparison and its remaining requested variants are outstanding. This finite result is not independent verification or a broad compatibility claim.
