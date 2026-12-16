# T-1876 participating-designer native measurements

Native measurement only, not Rust implementation, independent verification, review, Safety verification, or a merge decision. No repository edits. The unchanged installed public C++ API is the only engine executed. This artifact may be publicly retained in the permanent T1867-LATE-DEFAULT-001 evidence/regression record.

## Provenance and scope

Before measurements, read_pr(934) returned merged=true, closed=true, head 697ec1b8cff960802fc6a5e24819034a5ea5745c. This confirms the prerequisite publication, not a test of that Rust commit. Scratch checkout is 11776d843b531f5ce2b1cd98f222d88dd33bbe3e, recorded only as contextual environment; no product revision is claimed tested.

Reference: installed /usr/local libmodsecurity, pkg-config 3.0.17 and runtime "ModSecurity v3.0.17 (Linux)"; Debian g++ 14.2.0, Linux x86_64. Release archive SHA256 f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50. Compared 483 existing src/headers C++/lexer/parser release sources with the archive: none changed or missing. We did not modify/rebuild/instrument the installed engine. Installed library SHA256 e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0 (hash only; binary not archived). Linked component list and available build feature macros are retained, not a full environment dump. This checks the supplied release/source provenance, not reproducible-build equivalence.

Local offline dependency check: upstream LICENSE is Apache-2.0; upstream SECURITY.md and release CHANGES were inspected. CHANGES lists fixes including CVE-2026-52761, CVE-2026-52747, CVE-2026-42268, CVE-2026-30923 and CVE-2025-27110; relevant local release-note excerpts are retained. No vulnerability/security tests, advisory network lookup or complete current-advisory clearance is claimed. No Rust dependencies/lockfile changed; no Rust dependency admission performed. Cargo audit/deny were not needed or run.

Only trusted synthetic ASCII fruit/method pass/log fixtures, offline transactions, and empty-body phase-2 controls were used. No external inputs, real policies, network activity, interventions, probes, instrumentation, concurrency, or security testing. All sockets/addresses are inert strings passed to the public API; no server or client is created.

## Exact reproduction

Extract this source-only archive in any scratch directory containing the supplied reference install. The original working path was /tmp/t1876-native. No binary is retained.

    cd /tmp/t1876-native
    bash capture-provenance.sh
    bash run.sh
    python3 summarize.py > assertions.txt

run.sh regenerates the exact fixtures from generate.py, compiles the executable client using:

    g++ -std=c++17 -Wall -Wextra -pedantic client.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1876-native-client

It executes separate fresh processes for each loading mode, preserving stdout/stderr separately under raw/. commands.txt retains all 56 exact argument lists. Config is only the listed physical files; no includes, external config, host rules or environment-derived policies. Split means ordered repeated loadFromUri calls on ONE RulesSet, not independent rulesets and not source concatenation. Combined means ONE loadFromUri on combined.conf, whose bytes equal the ordered units concatenated without added separators. Each process has a fresh engine/ruleset.

Original minimal commands, executed separately:

    /tmp/t1876-native-client fixtures/original-minimal/00.conf fixtures/original-minimal/01.conf
    /tmp/t1876-native-client fixtures/original-minimal/combined.conf

00.conf is exactly:
    SecRuleEngine On
    SecRule REQUEST_HEADERS:X-Fruit "@streq kiwi" "id:986400,msg:'late'"

01.conf is exactly:
    SecDefaultAction "phase:1,pass,log,t:lowercase"

Every accepted ruleset is reused for three FRESH Transaction objects, ordered KiWi / LyChEe / KiWi. For each: processConnection("127.0.0.1",12345,"127.0.0.1",80); processURI("/orchard","GET","1.1"); add Host: fruit.invalid; add X-Fruit: current label; processRequestHeaders; read public tx.m_rulesMessages; processRequestBody with zero input bytes; read messages again. URI argument order is URI then method then version, independently checked by the known-method rule yielding GET. There are no body buffers, later phases, response inputs or intervention calls. Public RuleMessage m_rule.m_ruleId, getPhase(), m_message, m_data are retained. Build stdout/stderr are empty. Process exit 0 also represents recorded rule rejection; use load results, not exit status, to classify.

## Actual results

28 configurations x 2 physical loading modes = 56 native processes. 51 accepted rulesets x 3 fresh transactions = 153 transactions. summarize.py passed exact ordered message/phase/label/data assertions, load classifications and all observed stage returns. assertions.txt and observations.json retain normalized observations; raw logs preserve originals. No timestamp/address normalization was needed for the measured message fields. Snapshot after body is cumulative, not a second match.

All successful connection/URI/header-add/header-processing/empty-body stage returns were 1. No intervention/status result was read or inferred.

- original-minimal: split loads 1,0; combined loads 1. Both produce rule 986400 / phase 1 / label late / empty data on tx0 and tx2; no messages on tx1. This reproduces native acceptance and matching, not a Rust conclusion.
- late-data adds local logdata:%{MATCHED_VAR}; both report fruit/kiwi on tx0/tx2. This makes the lowercase observable directly rather than inferring only from the operator.
- earlier-default, before-and-after, multilabel: accept in both modes. Before/after labels appear in rule order; multilabel has pear then plum, both data kiwi. These distinguish true ordinary rule evaluation from a single fixed-label behavior.
- no-default: accepts but kiwi operator produces no messages for any transaction. no-default-exact (KiWi operator, still no local phase/action/default) accepts and reports fruit/KiWi at phase 1. Native's broader acceptance is measured, but this task must NOT introduce an unrestricted Rust fallback: keep fix scope at the characterized effective ordinary pass/log default and retain intentionally unsupported/error boundaries.
- phase2-default and phase2-before-implicit: accept but implicit phase-1 kiwi rule never logs, including after phase 2. A phase-2 transform is not inherited by implicit phase-1 evaluation.
- explicit-phase2 + phase2 default: no message at headers; phase-2 fruit/kiwi after empty-body processing. Explicit local phase is retained.
- explicit-local-phase with phase-2 default: no message; phase-2 lowercase does not apply to explicit phase 1.
- explicit-local-phase2 with phase-1 default: no message; phase-1 lowercase does not apply to explicit phase 2. explicit-local-phase2-exact with KiWi operator logs fruit/KiWi only at phase 2, positively confirming placement and no lowercase leakage.
- late-reset (t:none, kiwi operator): no message; late-reset-exact (t:none, KiWi operator): fruit/KiWi at phase 1. Both load successfully; local reset is effective.
- explicit-local-log: fruit/kiwi. explicit-local-nolog and earlier-local-nolog: no retained messages, demonstrating local nolog precedence before and after default declaration.
- fresh-no-default-explicit: local phase:1,pass,log and KiWi operator logs fruit/KiWi on tx0/tx2; no tx1 message. known-method logs method/GET on all three transactions, validating URI argument order and fresh isolation.
- late-plain-pass-log: accepts and reports fruit/KiWi without transformations.
- earlier-phase2-late-phase1 and late-phase1-later-phase2: accept and report phase-1 fruit/kiwi; a phase-2 uppercase default does not replace the effective phase-1 lowercase transform, whether placed earlier or later.
- late-default-metadata: default msg:'pear' accepts natively; local fruit label stays fruit, data kiwi. This is native evidence only. It is NOT permission to change scoped opt-in Rust metadata typed Unsupported rejection.
- error-missing-id: both modes reject before any transaction; missing ID parser error retained. Split stops at the failed first unit.
- error-duplicate-default: split accepts repeated loads 0,1 and yields fruit/kiwi; combined rejects duplicate same-phase SecDefaultAction.
- earlier-lower-later-plain and earlier-upper-later-lower: split accepts 0,1,0 and reports fruit/kiwi; combined rejects duplicate same-phase defaults. A plain later declaration does not clear earlier transformations under repeated loads; upper then lower retains lowercase result. These are intentionally NOT asserted split/combined-equivalent. Keep existing known error boundaries; do not generalize repeated-native-load acceptance to a combined file.

Unless specified as method, all positive fruit rows log only on tx0/tx2; tx1 LyChEe has zero messages, and tx2 reproduces tx0. Every successful combined/split observation agrees except the three explicitly listed duplicate-default configuration-context boundaries.

## Limits and handoff

This is participating-designer native characterization for the author, not independent post-fix evidence. Rust ordinary/composed APIs, current-head Rust reproduction after #934, typed errors and permanent regressions/registration remain the author's task; no Rust commands were run here. The exact original minimal input is unmodified, with variants separately named. Associate with public #919 comment 7777131240 at d74f10d86cf713d8fa66b3653bc6d0c88d6a0fec and T1867-LATE-DEFAULT-001, retaining that historical Rust outcome without pretending it was reexecuted here.

No production Rust/FFI/unsafe changed or executed. Direct and indirect affected project-authored §6.4 object scope of this measurement-only work: none. C++ native measurement is not production FFI and is not Safety evidence. The author must assess direct/indirect §6.4 impact of their actual fix separately.

No claims about audit sinks, intervention/status, arbitrary bytes/NUL, includes, chains, persistent data, concurrent transactions, bodies other than empty stage control, response/later phases, custom extensions, performance, full advisories or versions other than installed v3.0.17.

Author standing guidance: track build, tests, Clippy and formatting separately with command/revision/configuration/scope/outcome. A later failure does not erase earlier successes; fix and rerun formatting first for formatting-only failures; reuse unaffected valid results and rerun affected/unconfirmed checks while preserving required independent runs.
