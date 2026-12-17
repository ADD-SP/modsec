# Participating author-side BEFORE comparison: ordinary audit defaults

This is participating Designer evidence, **not independent verification**.
Measured Rust endpoint: `744339cd8fa68411fada54b3e7f713096baa0a3f`, verified task T-2233 `workspace.base`, in clean detached disposable clone. Production checkout untouched. Installed unmodified reference: v3.0.17, compiled C++ source against public pkg-config interfaces. See `versions.txt` for runtime identity and source archive checksum.

## Inputs and actual measurements

84 fixed ordinary pass/log files: Peach and altered Quince labels/IDs, SecRule and SecAction, phases 1/2/5, default declaration before/after rules, unrelated phase, reversed distinct-phase defaults, explicit audit/noaudit overrides, inherited actions and quiet controls. Each same physical file is read by both clients. Three independent transactions, in order, reuse each loaded set: PUT /fruit, GET /pear, PUT /plum; protocol 1.1. No network, intervention calls, audit sinks, audit output files, instrumentation, official suites, security fixtures or corpus were used.

Both clients load all 84 files successfully and complete all 756 paired phase snapshots successfully. 3,024 observable assertions pass: phase success, native-compatible retained ID order, cumulative native callback ID order, native in-memory H rendered ID order. These are scoped assertions, not full behavioral compatibility. Normalization retains transaction index and phase association; generated native transaction IDs and timestamps remain in raw text, but are not compared. Normalized JSON contains ordered IDs/labels/policy flags, phase results and raw Rust audit availability. Native return 1 and Rust Ok(Continue) are normalized to successful phase completion only.

**No difference found in native-compatible ordered retention, callback delivery, or rendered H record ID order.** Positive controls actually discriminate the channel: local `nolog,auditlog` retains a record; `nolog,noauditlog` does not; matched PUT versus unmatched GET discriminates SecRule, while SecAction retains on GET when its save gate permits. These are execution observations, not assumed precedence.

20/84 files have retained-record audit-annotation differences, without delivery/retention differences. For example `peach-rule-late-noaudit.conf` at tx0/phase1: native retained `223310 Peach true true false`, Rust retained `223310 Peach true true true`. `peach-rule-other-phase.conf`: native `223311 Peach true true true`, Rust `223311 Peach true true false`. Several SecAction defaults likewise have differing audit annotations. See `before-comparison.json` for each transaction/phase and both records.

Rust legacy `tx.messages()` is explicitly recorded as LEGACY separately from `message_visibility()`. Four files (two controls with altered labels) have legacy/native record-ID differences: local log,noauditlog and nolog,auditlog. These are separate channel behavior, not a new default-audit delivery discrepancy. Do not substitute the legacy API for native-compatible retained records or silently merge channels.

## Availability and limitations

All shared inputs configure SecAuditEngine Off, intentionally ensuring no native audit writer/sink is initialized. Public native `toOldAuditLogFormat(H)` unconditionally renders A/H/Z framing and retained records in memory even with the audit engine Off. Rust selected `audit_sections()` is unavailable and final `audit_decision()` is Some(false). These API availability differences are recorded, **not treated as comparable selected-record behavior**: unconditional rendering is not actual audit delivery or selection. Native audit-selection result is unavailable in this no-sink measurement. Policy annotation differences do not establish a difference in selection or delivery. No no-sink selected-audit parity claim is made. No speculative production edit is justified solely by these annotations under the task's stated condition.

Only ordinary finite unchained pass/log inputs are measured. No complete compatibility, unrelated logging, audit serializers, sinks, timing, concurrent state, security or safety conclusions. No public PR was cited, so there is no claimed public-example reproduction. Build succeeded separately; no product test, Clippy, fmt or Safety run is claimed by this evidence.

## Reproduction and preservation

Archive contains source clients, exact fixed inputs, commands, scoped versions, raw and normalized observations, assertions and report, but no compiled binaries, target directory, source checkout or process environment. Preserve `inputs/` unchanged between BEFORE/AFTER; `inputs.sha256` fingerprints their bytes. `make_inputs.py` documents construction but must NOT regenerate an already measured input set. Native raw text includes nondeterministic timestamp/transaction IDs; compare normalized observations while preserving raw provenance.

Extract anywhere; provide an authorized local source repository containing the exact commit:

```
./reproduce.sh /path/to/modsec 744339cd8fa68411fada54b3e7f713096baa0a3f rerun
```

The script checks exact endpoint and clean source, compiles clients from source offline using the preserved client lock, and reads the same physical files. See `reference.cc`, `client/src/main.rs`, `compare.py`; all fields used are public. It creates only scratch build/observation files. For an AFTER request, retain the same physical `inputs/` and clients, switch only the disposable Rust source to the requested exact production checkpoint, rebuild, then compare against the already measured reference records (do not rerun merely for packaging).

## AFTER status

No production change/checkpoint was made: the task explicitly disallows a speculative implementation when no distinguishing measurable delivery behavior is established. Consequently Rust AFTER is **not applicable and was not run**, and no combined BEFORE/AFTER compatibility claim is made. The paired reference+Rust BEFORE measurements above are actual executions. A future concrete exact-production-checkpoint request can reuse the preserved physical inputs; documentation/evidence-only commits do not warrant repeating the same Rust measurement merely to rename its endpoint.
