# T1191: Outer-quoted target lists

- Category: feature / compatibility
- Status: implemented; scoped differential confirmed on the recorded local fixtures
- Scope: ordinary `SecRule` target fields enclosed in double quotes; comma and pipe list separators. Operator argument envelopes are excluded.
- Discovered on: assignment base `92762f6a7ed660c0b0b771002ec74908c118538c`; implementation commits are in PR #652.
- Input: see `crates/modsec/tests/outer_quoted_targets.rs`.
- Rust observed: both list forms are accepted; for `REQUEST_METHOD,REQUEST_URI` with `@streq POST`, and `REQUEST_METHOD|REQUEST_URI` with `@streq /fruit`, ordinary `pass,log` rules produce their respective message on matching synthetic requests; fresh nonmatching transactions retain no matching message. Text and labeled in-memory sources agree. Leading/trailing/repeated separator cases reject.
- v3.0.17 observed locally (unmodified installed 3.0.17, package reports `3.0.17`; archive SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`): `"REQUEST_METHOD,REQUEST_URI"` and `"REQUEST_METHOD|REQUEST_URI"` load successfully. The comma form with a following space (`"REQUEST_METHOD, REQUEST_URI"`) is rejected at line 2, column 38 (`FREE_TEXT_QUOTE_MACRO_EXPANSION`). Thus list spacing is semantically significant; tests now use the accepted no-space comma spelling. Native standalone harness ran the shared rules in `T1191-outer-quoted-targets.rules` over four synthetic method/URI pairs. Both engines load two rules; outcomes agree: POST `/fruit` retains IDs 990101 and 990102; GET `/fruit` retains 990102; POST `/other` retains 990101; GET `/other` retains none. All are `pass,log`; native phase result is 1. Rust test asserts the same message counts/content and `Outcome::Continue` for matching and fresh nonmatching transactions. Raw native output, harness, and fixture are adjacent.
- Reproduction: `cargo test -p modsec --test outer_quoted_targets --locked`.
- Root cause/fix: generated SecRule grammar admits one outer-quoted target field; the generated target-list grammar treats comma and pipe as separators while retaining selector/regex contents atomically. See PR #652.
- Permanent Rust regressions cover all three loading paths and four independent transactions (POST /fruit, GET /fruit, POST /other, GET /other); malformed separators include whitespace after comma as a native-rejected control. Existing target-list unit tests continue to cover quoted selector keys and regex alternation/interior commas.
- Scope limitation: the conformance fixture is a bounded pass/log target-list case, not broad SecLang compatibility evidence. The separate native probe artifact in the task evidence measured 43 rules across 3 load APIs; it is not claimed as independent verification.

## Reproduction commands and raw evidence

- Native environment: `pkg-config --modversion modsecurity` → `3.0.17`; reference archive SHA-256 is recorded above.
- Native: `g++ -std=c++17 verification/gaps/T1191-outer-quoted-targets-native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1191-native && /tmp/t1191-native`.
- Rust: `cargo test -p modsec --test outer_quoted_targets --locked`.
- Inputs: `T1191-outer-quoted-targets.rules` is the native fixture; Rust test contains equivalent text and exercises text, file and labeled sources.
- Raw stdout/stderr: `T1191-outer-quoted-targets-native.raw` and `T1191-outer-quoted-targets-rust.raw`.
- Native rejects the spaced comma list (`REQUEST_METHOD, REQUEST_URI`) at line 2, column 38, while accepting the same no-space comma form and pipe form. Rust's generated target-list parser now rejects whitespace after comma but retains pipe support. This rule is grounded in the measured native boundary, not a general whitespace normalization.
