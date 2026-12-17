# GAP-0110: SecAuditLogParts payload semantics incomplete

- Category: functional missing
- Status: partial
- Scope: host-visible audit section projection
- Discovery revision: T-265 implementation

`SecAuditLogParts` selection and mandatory A/Z ordering are implemented, with currently available facts exposed for B (request headers), F (response headers), and H (matched-rule message metadata). The engine does not produce serial audit-log records or a file sink. Request/response bodies (C/G), intermediary/trailer/file data (D/E/I/J), producer-specific payloads, formatting/escaping, and exact serialization are not implemented. Selected unsupported sections are identified but have no payload.

## Bounded reference observation

An isolated probe against installed unmodified ModSecurity 3.0.17 used a disposable private directory, Serial audit output, one synthetic `/fruit` request, and a harmless matching rule message. Raw configs, probe source, command, stdout/stderr and audit records are retained in artifact `4e06bd66-3fbf-48c5-932e-504682aa2e09` (SHA-256 `8127474d0fd20dd24db8ed6dae11e79a9e48f416a75db4e92338ae44904ed530`). With no parts directive, sections observed in output order were A/B/F/H. Explicit `ABIJDEFHZ` produced A/B/D/F/H/I/J/Z; explicit `A` produced A/Z. A and Z are mandatory, and output follows canonical order rather than directive order. The recommended-config fixture explicitly specifies `ABIJDEFHZ`; that selection is not the omitted-directive default. The engine default and regressions now distinguish these cases.

Further isolated probes used the same unmodified v3.0.17 installation and private serial sinks. Empty, unknown (`ABQ`), and lowercase directives were rejected; repeated directives loaded, and two sequential transactions established last-directive-wins output for both orders (ABFHZ then A yielded A/Z; A then ABFHZ yielded A/B/F/H/Z). The matched synthetic fruit rule's message was in H; the no-match transaction had empty H. A transaction that called processConnection then processLogging without URI, headers, or phase processing emitted A/Z. Sources, raw logs, commands, and limitations are recorded in PR comments/artifacts 7714803257, 7715161483, and 7715284810. These are bounded observations, not a complete compatibility claim.

Explicit response-header payload coverage, bodies, all partial-phase/error paths, and exact serialization remain unverified. The supported message view corresponds to H, not I; I remains an unsupported selected section with no payload.

The vocabulary also includes K. Against installed unmodified v3.0.17, private Serial-sink probes loaded `SecAuditLogParts K` and `SecAuditLogParts ABFKHZ` successfully. The K-only record contained mandatory A, an empty K section, and Z; the ABFKHZ record included K as an empty section after H. The public source's `Transaction::toAuditLog` emits K framing but contains a `TODO: write audit_log K part`, so this implementation accepts/exposes K as a selected section with no payload, without claiming K payload semantics. Probe used a synthetic `/fruit` request and harmless fruit-label rule; exact probe summary and observations are retained in artifact `e03c0108-8b1e-4a2e-b667-284f1a4f75bb` (SHA-256 `f292dc8887e7328e9f18b87704cd10772bec5be34b147cfe5cc967d3697c2d0c`).

### Transaction-local `ctl:auditLogParts` (T-900)

The public rule control accepts ordinary local `ctl:auditLogParts=+B` and `ctl:auditLogParts=-B`. It updates the transaction's copy of configured section membership when its rule matches; the rule set and other transactions remain unchanged. Multiple actions are sequential and idempotent for an already-present/absent B. A and Z remain mandatory, and the projection remains canonical. Malformed and unsupported values are rejected during load. Permanent synthetic coverage is in `crates/modsec/tests/audit_log_parts.rs`; it exercises match, miss, fresh transaction, malformed controls, and both two-modifier orders. The host projection exposes section membership and borrowed facts only; this does not establish complete native audit serializer parity.

#### Reproducible native comparison (participating designer measurement, not independent verification)

Evidence artifact `T900-native-fruit-parts` is retained as `2035c814-320b-4623-af5c-765fb62398cd` (SHA-256 `9a1a5a72cd670e4155d65c75ed1218f1b66752e85abc71833f1ff8206eb36c37`). It contains the full bilingual report, `client.cc`, `run.py`, generated configuration/input fixtures, exact `command.json` argv, raw stdout/stderr, `stored.log` files, environment and source provenance. In the supplied reference image, extract the supplied v3.0.17 archive into a private temporary directory and run:

```sh
c++ -std=c++17 -Wall -Wextra -Werror client.cc $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o client
python3 run.py
```

The runner writes private `rules.conf`/Serial Native audit sink paths and invokes `client <rules.conf> <inputs-file>`; no server or network is used. Four inputs share a single loaded ruleset, in order: `Apple: pear` control, `Apple: apple` match, `Apple: pear` miss, `Apple: pear` fresh transaction. URI is `/apple`, method POST, body `banana`, response status 200; `Content-Type: text/plain`. Exact fixture rule: `SecRule REQUEST_HEADERS:Apple "@streq apple" "id:9301,phase:1,pass,log,msg:'apple',logdata:'banana',ctl:auditLogParts=+B"`. With baseline AZ, actual stored section membership is AZ / ABZ / AZ / AZ. With baseline ABCZ and `ctl:auditLogParts=-B`, it is ABCZ / ACZ / ABCZ / ABCZ. The raw stored logs, not internal modifier state, are the membership oracle. The native probe also measured action ordering: AZ with `+B,-B` yields AZ on all four records; ABCZ with `-B,+B` yields ABCZ on all four. It tested both actions in one action list and in separate matching rules. Seven malformed controls (`+`, `-`, `+Q`, `B`, bare control, `+b`, and empty value) were rejected during load. Full cases and raw outcomes are in the artifact. This evidence uses synthetic data and a fixed-On eligibility setting and makes no claim of complete serializer or error/intervention parity.

### Identity-bound A/Z serialization increment (T-2084)

The public synthetic comparison `#7791860896` on `f293a5c0de00604ec43bbb2ee9cc5d35e7bb7c0f` records the earlier A/Z observation and layout; this increment does not claim that its observed behavior generalizes beyond the supplied cases. `Transaction::serialize_audit_serial` binds its A-header identity to the effective transaction identity and requires explicit timestamp, UTC offset and provenance. Missing identity and incomplete facts are typed failures; generated identity is opt-in through `transaction_with_correlation`. Existing `serialize_audit_text` host-controlled API remains unchanged. This remains partial: broader native formatting, timezone acquisition and additional section payloads are not claimed. Regression coverage is in the shared `audit_text` target.


The participating designer's T-2084 native-only measurement is preserved in report artifact `5ed35ed1-030a-4de7-9c6b-50d5ac120861` and reproducible source archive `aea432ee-b1c6-4980-8f56-ac04537f26b0` (SHA-256 `8976f34974c2ff689f404f701314144eed64dc3d045718df981261d1b8939448`). It observed `--BOUNDARY--A--\nDD/Mon/YYYY:HH:MM:SS ±HHMM ID client port server port\n\n--BOUNDARY--Z--\n\n`, constructor-time timestamp projection and stable identity across a repeated release with a new boundary. Rust intentionally does not claim automatic timestamp acquisition, generated boundary parity, or whole-gap closure; the new API accepts explicit timestamp/offset/provenance and boundary.

### Ordinary response text line rendering (T-2425; open bounded observation)

Independent integrated-main finding #1153 / comment `7808746510` observed that
for selected E, ordinary response bytes `guava` + LF + `quince` were rendered
by unmodified v3.0.17 as printable `guava\\x0aquince`, whereas Rust emitted a
literal LF. This was reproduced in AEZ and combined AZFECB. The paired public
consumers used POST `/orchard`, HTTP/1.1, response 200, and matching
`text/plain` metadata; outputs also contained the known-answer method/URI
checks. The report says 15/17 complete normalized records matched, with the two
mismatches solely E's LF; request C retained literal LF. Empty/unselected
controls, selected-but-empty/absent trailing E, and ProcessPartial prefixes
were included. The referenced source-only reproduction artifact is
`6cd83fd7-3abb-4c94-8422-77fc1c4d1f61` (SHA-256
`cf7789bcd6a77cd70a0ab030b4a3ab1d636b2700384ade0c6cdb959cf852bd21`).
The exact consumer source and raw fixtures are needed to reproduce that paired
run; this task's checkout did not expose the artifact contents, so they are
not restated here. Passive reference-source reading cited `toHexIfNeeded` for
E, unlike C. This increment escapes LF only in the selected nonempty E body in
`serialize_audit_serial`; C and host-owned facts remain unchanged. Regression:
`native_serial_escapes_lf_only_in_selected_response_body_text` in the shared
`audit_harness` binary. The initial LF-only observation did not claim handling of CR, arbitrary controls,
non-ASCII bytes, other processors, or sink behavior; seven adjacent native
controls were selected for further checks. Gap remains partially open pending independently reproducible
source/artifact retention and broader scoped observations.


#### T-2425 bounded AFTER comparison

The participating Designer compared the unchanged 22-case public synthetic fruit-label corpus at Rust checkpoint `d6c995643e5bfe2a19f0e2c464614fd71bc57ae7`, against the preserved native receipts (no native rerun). Twenty of 22 complete records matched; the two remaining differences were CR and CRLF in ordinary E text: Rust preserved CR bytes literally while native rendered them as printable `\x0d`. LF-only, internal/terminal LF, blank/space, processed-prefix cases and the original AEZ/AZFECB cases matched. All 22 messages matched; the expected-all-22 validator correctly reported failure because two body records differed. Thirteen preexisting controls remained equal. This is bounded evidence, not general arbitrary-byte serialization parity. The serializer now renders CR as `\x0d` as well as LF as `\x0a`, only for selected nonempty E payload bytes; request C and headers remain unchanged. Regression coverage in the existing `audit_harness` target asserts CR, LF, and CRLF rendering. A participating Designer then compared the final checkpoint `fd4f6022e63323a8308eff2a1dc8602e68ad6e7f` against preserved native receipts: 22/22 entire normalized Serial records matched, versus 13/22 before. This includes CR and CRLF rendering as native printable `\x0d` and `\x0d\x0a`; all 22 ordered messages and 110 successful phase receipts per engine agreed. The source-only report/archive is `dd439212-e7dc-4006-895e-a9d4b0801262` (SHA-256 `4d6acebd9b3baf1f8028f09513f7bbf08852d2fb230b9eeb8e14717d8c19c647`). This was a participating-author comparison against preserved native receipts, not independent verification or a native rerun. It reconstructed public synthetic body/selection fixtures because the original public client was unavailable; byte continuity was checked, but historical inode continuity was lost on restoration. No tests, Clippy, formatting, or §6.4 safety conclusion are claimed by that comparison. The result is bounded to these inert cases and is not arbitrary-byte or sink parity.
