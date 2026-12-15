# T-1283 native-only measurements

Designer agent-3131. Synthetic offline fruit labels only, ordinary phase-1 pass/log rules through the unchanged installed public v3.0.17 API. No Rust implementation, verification, network connections, instrumentation or repository edits. Native-only evidence for the author to preserve with §5.5 records; this is participating design evidence, not independent review.

## Reproduce

Extract the accompanying bundle into any scratch directory on the supplied reference image and run `./reproduce.sh` there. Inputs/configs are the `*.conf` files; `generate.py` records their exact construction, and all generated files are retained. The executable client source is `client.cpp`; the compiled client is included for convenience, but rebuild it using the recorded command. The C++ API adds `X-Fruit` from argv[2], URI `/fruit`, method `GET`, version `1.1`; calls connection then URI then request headers; reads retained public `m_rulesMessages` fields `m_rule.m_ruleId`, `m_message`, `m_data`. No socket is created. `fruit.invalid` is only an in-memory Host header. One fresh ruleset/transaction per process. Example individual reproduction:

```
./client default_lower_explicit_hex.streq.conf Pear
./client default_hex_explicit_hex.streq.conf Pear
./client order_upper_hex.conf Lime
```

The first produces only ID 7243, message `default_lower_explicit_hex_lower_once`, data `70656172`; the second only ID 7252, message `default_hex_explicit_hex_twice`, data `3530363536313732`. Each loads 5 rules, connection/URI/headers return 1, and MESSAGE_COUNT is 1. Each five-rule fixture tests all candidate strings under identical transformations; unmatched alternatives produce no message.

## Measured outcomes

`projection.raw.txt` retains actual `@rx ^.*$` results. For `Pear`:

| config basename | ID | message (same as config basename) data |
|---|---:|---|
| bare |7100|Pear|
| once |7101|50656172|
| twice |7102|3530363536313732|
| default_only |7103|50656172|
| default_lower_explicit_hex |7104|70656172|
| default_hex_explicit_hex |7105|3530363536313732|
| default_hex_reset_hex |7106|50656172|
| default_hex_hex_reset |7107|Pear|
| default_hex_hex_reset_hex |7108|50656172|
| default_hex_reset |7109|Pear|
| default_phase2_hex_explicit_hex |7110|50656172|
| default_lower_hex_lower |7111|70656172|
| default_lower_lower_hex |7112|70656172|
| default_declared_after |7123|70656172|

Every successful projection LOAD 1, empty ERROR, connection/URI/headers 1, one message. `lower_twice.raw.txt` independently measures explicit lowercase,hexEncode,hexEncode without a default: ID7125 data `3730363536313732`. Literal discrimination candidates were transcribed only from actual projections, not computed guesses. `discriminate.raw.txt` retains actual IDs/messages for all 12 candidate fixtures. Single hex with phase-1 lowercase default is discriminated from twice hex; a phase-1 hex default plus one explicit hex agrees with the twice-hex control. Resets clear preceding default/explicit transforms in the tested positions.

`default_declared_after.conf` literally puts its phase-1 default declaration AFTER the rule. Actual data is lower-once `70656172`, including in the five-rule discriminator (ID7313). Do not assume defaults are snapshotted when each rule is declared from these tests.

For `Lime`, order.raw.txt records default phase-1 lowercase with explicit uppercase,hexEncode (ID7120, `4c494d45`) versus hexEncode,uppercase (ID7121, `6C696D65`); both have one message. Phase-1 lowercase plus separate phase-2 uppercase default with phase-1 explicit hexEncode gives ID7122 `6c696d65`. Explicit order therefore matters in these observations. This is not evidence about unexecuted phase-2 rules or fallback.

Boundary: empty X-Fruit is retained and matches each of seven selected @rx projections once, with empty m_data (empty.raw.txt). It cannot distinguish once/twice and is not claimed as discrimination evidence.

Error: `unknown_transform.conf` returns LOAD -1 and parser ERROR naming `t:fruitLabelUnknown`; no transaction is created (projection.raw.txt). This tests only that spelling, not a general error taxonomy.

## Environment, provenance, limitations

See environment.txt and ldd.txt. pkg-config and runtime report v3.0.17; archive SHA256 is the mission-pinned `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. Local source/archive comparison covers 5596 regular files; only 15 generated dependency `.Plo` files differ, no missing archive files (source-comparison.txt). No native source changes were made. Existing /usr/local library is dynamically linked; library hash and full dependency resolution retained. This is not a fresh native rebuild or an attestation of all binary build inputs. Native license is Apache 2.0 (local LICENSE excerpt retained). No new Rust or third-party dependency was introduced. External advisory lookup was not performed because this assignment prohibits network/live interactions; no claim of advisory clearance is made. No security testing was performed.

Raw stderr includes native ordinary log warnings with wall-clock IDs; raw output is retained unmodified. Semantic summary uses rule IDs/messages/data and excludes only nondeterministic timestamp/transaction identifier from the summary, not raw evidence. No requests or body/response/logging phases, chained rules, includes, other scopes, disruptive actions, arbitrary bytes, or unmeasured phase-default fallback are covered. The author owns Rust comparison, fixes, regressions and repository preservation. This artifact alone establishes only the measured native observations, not a confirmed Rust gap or independent acceptance.
