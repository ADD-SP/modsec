# BODY-ARGS-LATER-001: parsed body arguments in later phases

- **Category/status:** function gap / implementation and regression coverage added; independent PR review pending.
- **Scope:** successful URL-encoded and JSON request-body argument parsing followed by phase 3, 4, or 5 evaluation. No file parts or delimiter behavior.
- **Reference:** unmodified installed libmodsecurity 3.0.17 (`pkg-config --modversion modsecurity` reports `3.0.17`; supplied official archive SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`).
- **Source revision:** T-812 base `cd305020061683b7f013675b2322b15960a37942`; implementation/test revision `1c9dd2bb5d48ef84387323009e17ee15c361742b`.

## Inputs and observations

The compact rules target the parsed `fruit=pear` value in a later phase and deny with status 418. Each transaction first executes request-header and request-body phases; phase 4 additionally uses response body access and a response body, and phase 5 executes the full prior pipeline. URL-encoded input also includes a query `fruit=query` control and repeated body fields `fruit=pear&fruit=plum`. JSON uses `{"fruit":"pear"}` and the processor-qualified ordinary argument name `json.fruit`.

On the official implementation, `verification/gaps/body-arguments-later-phase.cpp` compiled against the installed public C++ API with `c++ -std=c++17 ... $(pkg-config --cflags --libs modsecurity)`. The six runs (`phase=3,4,5` × `URLENCODED,JSON`) all loaded two rules and reported `denied=1 status=418`. This establishes that a successfully parsed body argument remains observable in each tested later phase for these inputs.

The Rust regression is `crates/modsec/tests/body_fields_later_phases.rs` and is run with `cargo test --locked -p modsec --test body_fields_later_phases`. It checks URL-encoded phases 3–5, JSON phase 3, response-body stage setup, the query-source control, repeated-value order (selecting the second value), per-transaction isolation, and caller-provided form-argument precedence. The regression passed at the revision above. Workspace regression command `cargo test --workspace --locked` also passed at that revision. This report does not claim exhaustive equivalence or exercise malformed body error paths.

## Implementation

After successful parse, later phase request views borrow the transaction-retained parsed name/value bytes without parsing the body again. Existing supplied form arguments take precedence. Body parsing status and errors are not changed by the projection.

## JSON source-membership regression follow-up

The later-phase projection previously attached retained JSON arguments as form arguments. This preserved aggregate `ARGS` but incorrectly populated `ARGS_POST`, `ARGS_POST_NAMES`, and the form count. The projection now retains the JSON source via `with_json_arguments`; URL-encoded projection and explicit form-source precedence are unchanged. No body reparse or parser/message/observer behavior was changed.

`crates/modsec/tests/body_fields_later_phases.rs::later_json_projection_remains_combined_only_not_form_membership` uses synthetic `{"fruit":"pear"}` JSON and checks phase-3 combined `ARGS`/`ARGS_NAMES` positive selection, `ARGS_POST`/`ARGS_POST_NAMES` negative selection, and zero `ARGS_POST_COUNT`. Existing tests retain JSON later-phase visibility, URL-encoded later-phase behavior, repeated controls, and host-supplied form precedence. Focused test command: `cargo test --locked -p modsec --test body_fields_later_phases` (4 tests) and `cargo test --locked -p modsec --test json_args_membership` (1 test). These are local implementation regressions, not an independent native comparison; native v3.0.17 follow-up remains assigned separately.
