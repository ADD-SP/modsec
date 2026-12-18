# T2839 bounded ActionUpdate replacement

## Design and implementation

`SecRuleUpdateActionById` now compiles allow (all/request/phase), pass and
redirect updates through a dedicated flow-update path. The generic rule ID map
accumulates updates in source order, suppresses declared disruptive actions,
preserves non-disruptive effects, retains the last allow scope, and lets pass
cancel a pending redirect. Declared explicit status is retained for redirects;
otherwise the redirect-compatible phase default or 302 is selected. No test IDs,
filenames, expected outcomes or fixture strings are recognized by production code.

Update redirects accept inert literal destinations and request-immutable macros
(method, URI, named request headers), not mutable collection macros. This bounds
the lowering's expansion timing. Unsupported update actions, macro families and
flow updates combined with ctl:ruleEngine return typed load errors. A binary
expanded URL returns a typed execution error. Ordinary redirect/drop admission is
unchanged; no URL is followed or fetched. No dependencies, FFI contracts, unsafe
blocks or unsafe impls were added or edited. Independent reviewers must assess
indirect impact of the safe compile/evaluation path changes.

Permanent tests are in `crates/modsec/tests/target_update_group/action_update.rs`:
original-style allow/pass/redirect rules, scopes, inherited block, defaults,
declared status, immutable macros/missing headers, repeated updates, unrelated
IDs, transaction isolation, side effects, binary/error/unsupported paths.

## Author measurements (not independent verification)

Code SHA: `f2686fdebc0a25761b3096f8d59a0271a03cd353` (main through
`18cdda9eef2608c349c956f50ba6fffc28e1704b`). Main
`02fdcf7010ec4728f1a38ed8cd1c4556fe07f853` was subsequently integrated cleanly;
publication checks are run again on the resulting exact head.

Reproduce in a clean assigned checkout with the Appendix A image:

```sh
bash verification/gaps/evidence/T2839/validate.sh
```

Job `job-0000000000004935`, exit 0, used a fresh job checkout and inherited Cargo
settings. `cargo test --workspace --locked`, nightly fmt check, workspace/all-target
Clippy with `-D warnings`, and locked reference replay build all passed. The
intended `target_update` suite ran 139 tests successfully. Raw commands, compiler,
Cargo, runtime version, dependency build information and configured flags are in
`paired-evidence.tar.gz:t2839-validation/commands.log`.

The official archive hash matches Appendix A, and 494 source/header files match
that archive byte-for-byte (`pristine.py`). The native public runtime reports
ModSecurity v3.0.17. No instrumentation or original suite edits were used. Fixtures
and transactions are private/local and inert; absolute destinations are data.

`fixtures.py` copies the six original config-update-action-by-id cases unchanged,
extracts three published T2809 reductions, and generates 130 author variants:
On/DetectionOnly/Off, phases 1/3, deny/block declarations, hit/miss, scoped allow,
pass, redirect macros, explicit status, repeated updates, SecAction, missing host,
and subsequent-rule TX observations. Raw input files, frames, native harness
source, stdout/stderr, structured results and comparison output are archived.

139/139 matched load acceptance and host phase intervention/status/destination
under the supplemental `host_compare.py` reader. That reader self-tests both
positive and mismatch paths, requires native phase return 1, and fails unknown
outcomes. It does not substitute for the ordinary paired tool or broaden its
coverage. Author evidence artifact: `c59da01f-8dd7-488c-80ae-498a3b85f0c2`,
SHA256 `4d5dc6923ab0819f375bdbe475876ba76cb802c0a3c217ff192ed9d4249154fc`.

## Honest residuals and coverage boundary

The unmodified paired runner exits 1: 126 cases have equal partial ordinary
message projections, one differs, and 12 redirect diagnostics are held by its
parser (`coverage=incomplete_execution`). Supplemental raw host-field comparison
covers those 12 host results only, not their logs or official assertions.

`variants.json#124` (redirect update followed by pass) cancels intervention on
both sides but native retains disruptive message classification while Rust emits
an ordinary message. This is permanently retained as open
`REG-UPDATE-ACTION-MESSAGE-001`, not declared compatible. The input and both raw
results are in the archive and reproducible with the command above.

This is a bounded load/flow fix, not full ActionUpdate or §5.3 parity. deny/status/
drop update roots and other unsupported action forms are not implemented here.
Mutable macro families, ctl:ruleEngine combinations, chain/body combinations,
complete audit/error/debug streams, metadata/captures/collections not exposed
through later rules, and separate native connection/URI return equivalence are
not claimed. No random-validation count is claimed. The original three Gaps
remain open pending independent retest and remaining scope; no self-closure.

## Current-main reconciliation

Integrated main `ebf56700fc911c6e59ed9756e267a952526f665f` cleanly after the
merger's baseline request. This includes #1373's ordinary collection-count regex
admission/capture evaluation and #1335's request-body rejection changes. The
compiler overlap is in variable admission/count operator selection, not flow
update lowering; evaluator overlap is in body metadata/count matching, not the
redirect branch. No manual merge resolution or production-code change was
needed. Existing grouped `target_update`, `request_count` and
`request_body_contracts` suites cover the affected integrated paths; full locked
workspace checks and paired local fixtures are rerun on this publication head.
Exact commands, outcomes and artifacts are recorded in the PR after completion,
not inferred from earlier revisions. All residuals above remain unchanged and
open. Ordinary redirect coordination is tracked separately from count admission;
redirect destinations remain host-only data, never traffic.
