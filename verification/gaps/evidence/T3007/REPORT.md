# Independent action-gap verification (T-3007)

## Scope and provenance

Independently executed on main checkout `00b7c8e8157936cb7abd0bc8e87f732201116268` before these evidence-only edits. The installed `/usr/local` reference is v3.0.17 (`pkg-config --modversion modsecurity` = `3.0.17`; `pkg-config --cflags --libs modsecurity` = `-I/usr/local/include -lmodsecurity`). The Appendix A source archive SHA-256 is `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. All fixtures are benign and local; no external traffic or sensitive payloads. Author evidence was retained unchanged.

## REG-ACTION-ALLOW-001 and REG-ACTION-BLOCK-DEFAULT-001

Executed the preserved T2785 native public-API fixture matrix independently:

```sh
g++ -std=c++17 -Wall -Wextra -Werror verification/gaps/evidence/T2785/native.cpp -o /tmp/t2785-native $(pkg-config --cflags --libs modsecurity)
python3 verification/gaps/evidence/T2785/probe.py
cargo test -p modsec --test default_action_groups --locked
python3 verification/gaps/evidence/T2785/compare.py
```

Native probe exited successfully; comparison reports **36 measured projections match**, with the same two `ctl:ruleEngine On/Off` control capabilities held and negative controls passing. Preserved original action-allow records #1/#2/#3 are accepted in native and Rust; action-block #2 is accepted and denies with status 400 in both. Original action-block #1 remains rejected in both. The Rust grouped suite reported 81 passed, 0 failed, and 2 ignored; 83 tests were discovered in total. The two ignored tests require the pinned CRS checkout and are not counted as passed. Outcomes are limited to the recorded phase/intervention/message projections and fixture matrix, not full logs, CRS, arbitrary combinations, or complete parity. The original records remain open for broader held scope; their independent retest marker means scoped independent confirmation, not blanket closure.

## INHERITED-BLOCK-INPUT-PAIR-001

Replayed the preserved T2821 original-evidence reproduction script:

```sh
python3 verification/gaps/evidence/T2821/reproduce.py
cargo test -p modsec --test default_action_groups inherited_block_pair --locked
cargo test -p modsec --example action_flow_probe --locked
```

The script passed its default-input fault reproduction and explicit POST/GET and framed positive/negative controls using the preserved unchanged-source fixture. With corrected identical inputs, POST /ordinary yields the native denial/intervention 418 and Rust deny 418/rule 28001; GET /ordinary yields no intervention and the following ordinary rule 28002. Reuse POST/GET/GET/POST agrees in the retained observations without cross-transaction leakage. The two grouped permanent regressions passed (2/2), and example tests passed (2/2). The old comparison was a verification fault because its Rust invocation used default GET `/path1?key=value`, not the native POST frame. This confirms the specific fixture mismatch and corrected scoped behavior, not historical engine behavior or general parity. Historical direct execution, complete debug/error/audit equality, and unrelated phases/operators remain unclaimed.

## Checks, limits, reproducibility

The commands above ran with locked Cargo dependencies and inherited Rust flags; no dependency or production code changed. Native helper is temporary at `/tmp/t2785-native`. Re-run from repository root. The targeted tests intentionally show discovered test counts: the action group was 83/83 and inherited pair 2/2; example target 2/2. No workspace-wide test, Clippy or fmt was necessary for this evidence-only report/JSON update; the preserved author engineering checks cover the same Rust source, but are not represented as independent runs here. The evidence source SHA above is the exact tested baseline; this report and three structured-record updates are a separate documentation-only commit. Held areas remain open as recorded in each JSON and prior evidence.
