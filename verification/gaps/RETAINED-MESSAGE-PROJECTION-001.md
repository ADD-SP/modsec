# RETAINED-MESSAGE-PROJECTION-001

- Category: functional regression.
- Status: author repair; independent integrated confirmation pending.
- Observed revision: `431dbfee7f61d6a6b1f8ca60e8efbae5c8a39d7d` (includes #1625 and #1626).
- Scope: ordinary retained message expansion, final candidate context, same-rule TX readback, registered variable providers.
- Task: T-3443.

## Root cause and repair

The #1611 standalone `pre_action_metadata` clone bypassed the final message
expansion branch wholesale. Its initial projection cannot replace the final
candidate/context, own-action TX, registered provider, or byte-preserving
projection. On this integrated baseline `label_semantics` failed four cases
(174 passed): `tx_mixed_projection`, `tx_pattern_exclusion`, `tx_pattern_order`,
and `tx_positive_union`. Raw baseline stdout artifact:
`0766d72b-80f8-4c29-96a0-1b40bbd8a510` (stderr
`86e8c401-dd63-4628-94df-7c7bbab831f9`).

Restore the final projection, but capture only message macro tokens referring
to a member affected by an executing expiry action, before the destructive
operation. Captured bytes are substituted without re-tokenizing them; other
macros still observe their existing final projection. Preserve #1626's separate
logdata capture and #1625's original message octets. Do not revert evaluate.rs
or change traversal/action scheduling.

Permanent new regression:
`message_logging::dynamic_message::expiry_freezes_only_its_member_while_own_tx_and_match_metadata_finish`.
It checks nonempty/empty IP values, pre-expiry own message and logdata, final
TX and match context, later absence, and ruleset reuse. Existing error-path
coverage remains `--lib expirevar` (6 passed), and all three original
`--lib ip_macro_in_own` controls pass, including the original `m=pear`.

## Reproduction and bounded native evidence

```
g++ -std=c++17 verification/evidence/ip-expiry-native/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t3443-native
/tmp/t3443-native verification/evidence/retained-message-expiry/mixed.rules
cargo test -p modsec --locked --test message_logging expiry_freezes_only
```

The unmodified native runtime reports `ModSecurity v3.0.17 (Linux)` and
pkg-config 3.0.17. Archive SHA-256:
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Both callback and retained native records report rule 459012
`ip=pear;tx=plum;match=GET`, logdata `ip=pear;tx=plum`, then rule 459013
`gone=;tx=plum`. Raw native stdout artifact
`1ab70d82-a534-4f29-87ce-7d81d758a976`; empty stderr artifact
`9928acf9-6781-43b9-bab6-c6c483e9a880`.
No instrumentation or external traffic. This is author evidence, not independent
confirmation. The Rust boundary test also seeds IP via the public collection API;
the native fixture uses a separate seeding rule.

## Affected regression results and distinct residual

Command (exit 101, no pipe/tee):

```
cargo test -p modsec --locked --test label_semantics --test chained_rules --test message_logging --test target_update --test extension_regressions --test collection_state --test audit_harness --no-fail-fast
```

Label 178 passed; chained 132 passed / 1 previously ignored; collection 157
passed; extension 167 passed; message 318 passed (before adding the new test);
target update 160 passed. Audit 93 passed / 1 failed. Raw stdout artifact
`eca82740-1836-48c9-b8a6-639180b949e0`, stderr
`0b2b599d-5701-4af4-bc72-94904c784e0f`.

Distinct residual: `audit_harness::section_h::json_h_invalid_utf8_message_is_lossy_in_both_audit_formats`
expects lossy replacement bytes from message interpolation. Restoring original
message octets instead makes strict JSON serialization return `InvalidContext`.
Do not weaken the test or discard #1625 byte preservation to hide this conflict.
Full locked package run and residual mapping pending.

## Safety and dependency inventory

Safe owned-byte capture/substitution only. No new dependency, unsafe/FFI object,
contract, ownership/lifetime, thread-transfer or resource teardown change.
Existing operator/FFI call paths and inputs are unchanged; no indirectly affected
unsafe object identified by author screening. Independent review remains required.

## Audit counterexample: stale interpolation assumption, not byte loss repair

Author retested the **original** 279507 rule and `X-Fruit: ff0a` bytes against
unmodified v3.0.17; permanent fixture/probe:
`verification/evidence/retained-message-bytes/{rules.conf,native.cpp}`.

```
g++ -std=c++17 verification/evidence/retained-message-bytes/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t3443-byte-native
/tmp/t3443-byte-native verification/evidence/retained-message-bytes/rules.conf /tmp/t3443-bytes
```

Native callback and retained record both contain `ff0a`. Native Serial H contains
`[msg "\xff\x0a"]`, not `[msg "\xef\xbf\xbd\x0a"]`. Native JSON contains the
literal invalid UTF-8 octet `ff` followed by the JSON escape `\n`; it does not
replace it. Raw artifacts: probe stdout `01deea3a-cc8e-44bb-bb99-48e232eaab41`,
empty stderr `f915db08-41a8-4cf4-b70c-c168467689f7`, JSON
`3aa7374e-66b8-4a33-9b5d-42c845de15b9`, Serial
`8923c60e-c049-4a2b-9c38-95f8a525bcdc`. Runtime/pkg-config 3.0.17; archive
hash as above. No instrumentation. Timestamps, server ID and unique ID are
nondeterministic; the reported message byte fragments are not normalized.

Rust's deliberately bounded JSON API returns typed `InvalidContext` for invalid
UTF-8 (see `audit_message::quote` and the existing invalid-response-header test).
The public `RuleMessage.message` String view is lossy; `message_text_bytes` and
Serial rendering are not. The project test's claim that interpolation must first
replace bytes was therefore false. Correct that **project-only** expectation,
retaining the original rule/input and test selector, and add separate exact raw,
lossy String, occurrence-boundary, JSON error, and Serial positive/negative byte
assertions. No official input/expectation changed. Audit target now 94/94 passes.

Bounded API limitation remains explicit: native can emit invalid-UTF-8 JSON;
Rust's strict serializer rejects it instead. This repair does not extend JSON's
supported domain, hide the difference, or claim full native JSON compatibility.
