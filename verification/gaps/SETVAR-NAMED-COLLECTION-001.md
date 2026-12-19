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
