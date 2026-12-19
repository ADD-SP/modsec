# SETVAR-NAMED-COLLECTION-001

- Category: semantic difference
- Status: fixed; native independent observation pending
- Scope: rule-language setvar destinations using named collections other than TX
- Found on: `64983618a8142f041636ac3dfe611f1e5502f4f5`
- Fixture: `/opt/modsecurity-3.0.17/test/test-cases/regression/action-setuid.json#1` (unmodified)
- Input: the fixture's four rules and GET request with Host, User-Agent, Cookie, and URI `/?key=value&key=other_value`.
- Rust before: request-header processing failed with `State(InvalidName("USER.score"))`.
- Native: expected fixture outcome is HTTP 200 and debug record `Saving variable: USER:score with value: `; independently paired runtime output is still to be captured.
- Root cause: setvar namespace normalization stripped only `TX.` before applying the unprefixed member-name validator. Consequently `USER.score` was rejected.
- Fix: generic rule assignment normalization removes any collection namespace before validating the member. No fixture or rule identifiers are special-cased.
- Regression: `official_setuid_fixture_user_collection_setvar_is_accepted` in `crates/modsec/tests/phase1.rs`; public Engine/Transaction API using the exact rule and request content.
- Reproduction: `cargo test -p modsec --test phase1 official_setuid_fixture_user_collection_setvar_is_accepted --locked`

## Phase 1 evidence update (T-3408)

The named-collection destination regression is covered by the public-API test above. The committed test loads the exact `action-setuid.json#1` rules and processes the fixture request; this distinguishes the former `State(InvalidName("USER.score"))` rejection from acceptance. The generic setvar destination normalization strips the collection namespace before member validation, so this is the same root cause and not a separate dynamic UTF-8 extraction failure. The destination `USER.score` is static ASCII; the runtime dynamic content in the fixture is in `setsid`/`setuid` operands, not the setvar destination. SESSIONID/USERID acceptance and runtime behavior are tracked separately in `USER-SESSION-IDENTIFIERS-001`.

Phase 1 does not require a per-PR native paired observation; independent observation is deferred to main integration. This status is therefore not a blocker for this rapid-iteration PR. No broader fixture-parity claim is made.
