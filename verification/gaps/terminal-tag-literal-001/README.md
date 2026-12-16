# T-1943 participating-designer paired measurement

Measured author PR #970 head: 6b512c948d355bd25a258a48ea057a4b70988f99.
Measured actual task base: 80dbd44d69ce917f379a0a4b1d8695a44581f63b.
This is supplemental participating-design evidence, NOT an independent review,
approval, merge decision, broad compatibility statement, or gap closure.

## Actual results

53 deterministic configurations / 119 physical files were actually loaded by
freshly compiled public API clients in clean scratch container
7089b644-049e-4c3f-8693-4825d3096d12 (clean=true, preheated_from=null).
Every client reads the SAME physical fixture paths and manifest.
- Unmodified installed native v3.0.17: 53 accepted, 0 rejected; 212 fresh
  transactions, 1272 phase snapshots.
- Author head: 45 accepted, 8 rejected; 180 fresh transactions, 1080 snapshots.
- Task base: 12 accepted, 41 rejected; 48 fresh transactions, 288 snapshots.
- All 45 head-both-accepted configurations agree with native on ordered retained
  message rule IDs, text, data and every tag occurrence/byte across all snapshots.
  All 12 base-both-accepted configurations likewise agree.
- 90 head static-label-to-retained readbacks are true, as are 24 at base;
  exact static message/tag hex, duplicate order and absent-ID Unknown are checked.
- Accepted native phase returns are 1; accepted Rust phase returns are
  Ok(Continue). These alone are not the verdict: independently constructed known
  answers for positive and negative transactions, exact labels and tag order are
  verified too.
- Input bytes/hashes remained unchanged. See summary.json, comparison.json and
  raw/validation.stdout. Validation succeeds while explicitly recording the eight
  remaining load differences; it does NOT mean full parity.

Original #937 comment 7780515251 / rule 97603 was recreated byte-for-byte:
engine line + continued REQUEST_METHOD rule with physical LF, no final newline.
It now accepts at author head and native; task base rejects. The matching PATCH
retains ID 97603, empty message/data and one tag:
6261736b65742e6e6f74652d36382122 (basket.note-68! followed by double quote).
POST and GET retain no messages; a second fresh PATCH reproduces the same tag.

## Remaining ordinary-label discrepancy (not newly introduced)

Eight reconstructed configurations are native-accepted but head-rejected with
invalid action list: six prior-sibling cases and two direct minimized controls.
Each has a complete preceding tag before the unclosed terminal tag.
Smallest directly executed control inputs/direct-prefix-1/root.conf is:
    SecRuleEngine On
    SecRule REQUEST_METHOD \
     "@streq PATCH" "id:97603,phase:1,pass,log,tag:'apple',tag:'basket.note-68!"
There is NO final newline. Native retains tags in order:
6170706c65
6261736b65742e6e6f74652d36382122
Head and base reject. The direct-prefix-2 control repeats apple twice before the
terminal tag and has the same load difference. Closed duplicate-tag controls
accept on both sides and preserve apple/apple/basket ordering.

Narrow source inspection (no edits): action_list.rs terminal_tag prefix excludes
the first ,tag: sequence, rather than recognizing complete preceding tag actions.
This accounts for the observed inability to reach the final unclosed tag.
The direct controls distinguish this prefix issue from Include ancestry.
The author was notified; no implementation correction is part of this bundle.

## Scope and provenance

Public #937 discussion was read to its end (16 entries, next_offset=null);
the entire comment and its final C++/Rust clients are retained in
provenance/public-7780515251.md. Public #970 review 6377655380 requested the actual
paired post-fix evidence. Public read_pr confirmed the exact measured head.
Additional T-1869 checkout was verified at
6e32e47781a5f2d630a71410ad3d7dc028dd930f; it was NOT a measured Rust endpoint.

Native source is exactly the inspected final public C++ client. Rust source is
the inspected final public Rust client, with additional static hex output and
Unknown-ID 99999 label readback; no engine internals or intervention queries.
Both were compiled afresh. No archived programs or scripts were executed.
No prototype patch was applied. No production source edits, instrumentation,
active policies, traffic, real fixtures/corpus, security or vulnerability tests.

51 initial cases:
- 12 direct: LF/CRLF continuation x EOF/LF/CRLF final ending x closed/unclosed.
  One is the exact public original; remaining cases are reconstructed variations.
- 27 nested Include: child/middle/root EOF/LF/CRLF combinations.
- 6 prior-sibling: preceding Include LF/CRLF x final Include EOF/LF/CRLF, child EOF;
  duplicate complete apple tags before the unclosed final tag.
- 3 complete duplicate-tag direct controls.
- 3 prior terminal-message controls (chosen ordinary basket label; not archived
  original feijoa fixture).
Two supplemental direct-prefix minimizations were then executed using the SAME
already freshly built clients, without recompiling unchanged sources.

Each accepted ruleset is reused for fresh PATCH, POST, PATCH, GET transactions,
with identical synthetic request/response API inputs and six ordered phase calls.
The prior sibling case has a POST-only pear rule; all other POST/GET observations
are empty. The native URI method call order matches the Rust request.
Cumulative message snapshots are not counted as newly emitted messages.
No normalization of deterministic label bytes/order is applied. Native rc=1 and
Rust Ok(Continue) are explicitly mapped successful phase results, not text-equal.

## Reproduce from inspected source

Prerequisites: Appendix A image/tools and installed unmodified local v3.0.17;
a Git checkout containing both measured SHAs. No production edits required.
Extract this source-only bundle anywhere, then:
    CHECKOUT=/path/to/checkout-at-6b512c948d355bd25a258a48ea057a4b70988f99 bash replay.sh

commands.sh verifies exact git HEAD, archives head and base into fresh temporary
directories, adds only the scratch example client there, creates unique clean
target directories, builds both using locked dependencies and -D warnings, builds
the native client with installed pkg-config, and executes both on the same files.
supplement.sh reuses those compiled clients for the two direct controls.
src/validate.py checks raw ordered results and independent known answers.
The replay overwrites generated manifests/results for its extraction path;
preserve a copy of original raw data if replaying. SHA256SUMS validates the
original bundle, not regenerated output.

Actual commands executed in this measurement, in order:
    bash /tmp/t1943-pair/commands.sh
    bash /tmp/t1943-pair/supplement.sh
    python3 /tmp/t1943-pair/src/validate.py > raw/validation.stdout 2> raw/validation.stderr

## Separate checks / limitations

Native client build: passed (g++ -std=c++17, pkg-config flags, local rpath).
Native execution: passed at v3.0.17 runtime, including supplement.
Rust head client+library build: passed (-D warnings, --locked, fresh target).
Rust base client+library build: passed (same flags, separate fresh target).
Rust head/base execution: passed as measurement processes; recorded rejected
loads are compatibility differences, not crashes or skipped successful tests.
Input integrity and known-answer validator: passed.
Cargo tests, workspace build, Clippy, formatting, coverage, official suites,
unsafe validation, and fresh dependency-advisory evaluation were not performed
by this supplemental assignment. No dependencies or production code changed.

No comparison of audit/error sinks, native static compiled-label getters,
interventions/status, captures, persistent state, timing, nonempty bodies,
following-rule/following-comment swallowing, unusual labels, active policies,
or full native grammar. Native host logger is intentionally silent; retained
public rule messages are observed. No claim to resolve all prior #937 gaps.
Only explicitly selected versions, source/archive/header/library hashes, build
settings and reproduction paths are collected. No environment dump or binaries.
