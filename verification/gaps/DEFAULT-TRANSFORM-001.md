# DEFAULT-TRANSFORM-001 — executable phase default transformations

- Category: semantic difference / functionality
- Status: implemented locally; independent re-verification pending
- Scope: ordinary phase-1 `REQUEST_HEADERS:X-Fruit-Label` candidates only; no chains or captures.
- Discovery SHA: `f09152172425bb6ff7f5e7683b7f92c93c44b5b8`
- Fix SHA: `09e58350a0f643464ecaaf7aaedaf48867da34c7` (initial executable lowering; subsequent rejection of invalid default `t:none` is being committed separately)

## Archived discriminator and pre-fix result

The persistent native observations in this record are the archived result set: the version/source, configuration, input, and load/intervention observations are tabulated below (including the twice-applied `hexEncode` discriminator). The original probe executable and `/tmp/dflt.c` were ephemeral and are not represented as a checked-in harness; the observations are preserved here rather than claiming a currently rerunnable native fixture.

The Rust regression's pre-fix run is independently retained here: at commit `80ed94d0505e914632ac128b117a1b531870ada1`, command `cargo test -p modsec --test ordinary_transformations --locked phase_default_and_explicit_hex_encode_compose_in_order` failed (exit 101): expected `Deny { status: 403, rule_id: 234202 }`, got `Continue`. The test passed on the fix commit and current PR head.

## Native v3.0.17 evidence

Source: unmodified `/opt/modsecurity-3.0.17` installed as `/usr/local`, version checked from supplied environment. A small local C API harness was compiled with `gcc /tmp/dflt.c -I/usr/local/include -L/usr/local/lib -lmodsecurity -o /tmp/dflt`. It adds `X-Fruit-Label: APPLE`, processes request headers, and prints load and intervention status. All rules below used `SecRuleEngine On` and synthetic local input only.

| SecDefaultAction | Rule match | Native observation |
|---|---|---|
| `"phase:1,pass,t:lowercase"` | `@streq apple`, phase 1, deny 403 | load=1; headers=1; intervention=1 status=403 |
| `"phase:1,pass"` | `@streq apple`, phase 1, deny 403, `t:lowercase` | load=1; headers=1; intervention=1 status=403 |
| `"phase:1,pass,t:lowercase"` | `@streq APPLE`, phase 1, deny 403, `t:none` | load=1; headers=1; intervention=1 status=403 (own `t:none` clears inherited lowercase)
| `"phase:1,pass,t:lowercase"` | `@streq apple`, phase 1, deny 403, `t:none,t:lowercase` | load=1; headers=1; intervention=1 status=403 |
| `"phase:1,pass,t:none"` | any rule | load=-1; line 1 column 16: `The transformation none is not suitable to be part of the SecDefaultActions` |

Native also rejects the alternate two-quoted-argument spelling `SecDefaultAction "phase:1,pass" "t:lowercase"` at line 2 column 33 (`syntax error, unexpected QUOTATION_MARK`). The permanent engine regression therefore uses the native single-list spelling. The former lowering unit expectation that default `t:none` clears prior default transforms contradicted native load behavior; it has been changed to assert rejection. Rule-level `t:none` remains accepted and resets inherited transforms in source order.

For a non-idempotent composition discriminator, unmodified v3.0.17 was separately run with `SecDefaultAction "phase:1,pass,t:hexEncode"`, an ordinary phase-1 `REQUEST_HEADERS:X-Fruit` rule explicitly declaring `t:hexEncode`, and input value `Pear`. The rule operand `@streq 3530363536313732` (hexEncode applied twice) loaded (`load=1`) and produced an intervention (`intervention=1`, status 403). This establishes one default plus one explicit execution; a single execution yields `50656172`, not the operand. The Rust public-API regression now checks this twice-applied value and a miss control, alongside no-default/single-explicit and default-lowercase/explicit-hex controls.

## Implementation and boundaries

Default transformations are resolved during loading with the same built-in/custom registry used for rule actions; unknown names remain typed load errors, never inert plans. Prepared transformation plans are seeded into each matching phase's rule sequence before its own actions. Existing rule action `t:none` clears that sequence, and subsequent transforms append normally. Byte-oriented transformation execution and the rule's `multiMatch` path are unchanged.

Explicit unsupported boundaries: action chains/capture redesign are not included; no native result is claimed for unrelated phases, response candidates, or all built-ins/custom transformation combinations. No second-argument SecDefaultAction syntax is accepted. `t:none` is unsupported in SecDefaultAction because native rejects it.

## Reproduction

`cargo test --workspace --locked`; focused fruit-label regressions are in `crates/modsec/tests/ordinary_transformations.rs`. Native probe outcomes above were obtained with the supplied unmodified v3.0.17 installation; `/tmp` harness and files are ephemeral and are not project sources.
