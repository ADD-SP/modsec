# T-1673 author-side paired measurements

This is participating-Designer §5.3 evidence, NOT independent verification, approval, or a §6.4 Safety report. No product, regression, Gap, GitHub, or installed native source edits were made. The author owns permanent regression/§5.5 and bilingual public documentation.

## Actual endpoints and runs

Before: task workspace.base 6c277fb9a71819e3cc820b8a91dbf206b28a1928.
After: explicitly assigned c2cffc6ecb638ebd45d2177afcf9ea446f4c385a.
Separate detached Git worktrees printed their actual HEADs; before is an ancestor of after. See environment.txt, *-revision.txt and pre-post.patch. The moving default-main endpoint was not substituted.

Installed public unchanged ModSecurity v3.0.17, public installed headers, C++17, pkg-config flags and runtime whoAmI. processURI was called with URI, method, version. rule_message.h included for m_rulesMessages. No instrumentation. Original tarball SHA256 is f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50. Native build/library/header hashes, ldd, tools/environment are recorded.

Both Rust endpoints used cargo run --locked -p modsec --example t1673_pair with distinct CARGO_TARGET_DIR directories target-before/target-after, not offline Cargo resolution. Both built and executed successfully. Native build and run succeeded. See run.sh and status.txt. Production build/test/Clippy/format admission remains the author's responsibility; no Clippy or formatting conclusion is claimed here. The final shell's diagnostic tail invocation failed after all four successful build/run steps; it did not invalidate their recorded successful outcomes.

The exact-name Rustdoc filter selected zero examples (rustdoc.stdout), which is not a test pass for the intended example. Corrected cargo test --locked -p modsec --doc actually ran 51 examples plus one compile-fail: all 52 passed (rustdoc-all.stdout). These are the existing endpoint examples; final revised readback documentation still requires the author's executable example.

## Inputs and observable comparison

One physically shared rules.conf and cases.tsv supplied all three runs. Four ordinary successful local synthetic fruit-labelled cases: apple 200 HTTP/1.1; pear 201 HTTP/2 updated to 204 between phases 3 and 4; plum-empty 202 empty protocol; peach-raw 203 byte label pear followed by ff. Raw and empty labels are boundary host inputs, not standards-valid HTTP version claims and not transmitted. GET /apple, no request headers/body, response Content-Type text/plain and body apple. Fresh transactions run sequentially against the reused ruleset, with a final fresh check. Only pass/log rules, no interventions or external traffic.

The four real phase-3/4 rules match RESPONSE_STATUS / RESPONSE_PROTOCOL using @rx ^, store the selected values in distinct TX keys and retain msg apple plus MATCHED_VAR logdata. This checks actual rule selection, expanded values, message order and later TX readbacks, NOT merely preloaded host fields. Native and Rust process request headers/body, response headers/body and logging in order. Host snapshots occur fresh, after attachment/before phase 3, after phase 3, after supported status update, after phase 4 and after logging. Raw return values are retained without asserting equivalence of numeric native returns and Rust Outcome.

normalize.py compares only common snapshots, preserving ordered messages, TX key identity and unavailable versus empty. It compares semantic rule ID/message/logdata, not nondeterministic presentation. It does not collapse transactions, compare incompatible APIs, or classify missing stages as passes. ordinary before/native: all 18 common snapshots equal; ordinary after/native: all 18 equal. A snapshot is not an independent case count. Four input cases only, no random quantity claim.

In pear, phase-3 TX/logdata retain 201 while updated host status and phase-4 TX/logdata become 204. In peach-raw, TX/logdata and typed/readback protocol retain 70656172ff without UTF-8 coercion. In plum-empty, both real phase-3 and phase-4 protocol rules run and retain empty logdata/TX values.

## Deliberately distinct host contract

Before the change, both scalar selectors return typed UnsupportedSelector even when typed fields exist. After, fresh unavailable fields return Ok(None); attached status returns one unkeyed decimal ASCII value; protocol returns one unkeyed raw byte value, including Some(empty) for an explicitly attached empty protocol. host-change.json contains the 44 changed raw lines, including fresh reads. All ordinary pre/post rule/TX/message results remain equal.

Rust can project attached response metadata before phase 3. Native's public processResponseHeaders(code, protocol) installs these fields as part of processing phase 3; the native pre-phase-3 fields are not populated. There is no asserted equivalent native selector/readback API.

Native AnchoredVariable::resolveFirst() returns null for an empty value BOTH fresh and after empty-protocol processing. Native evaluate() returns the empty string in both cases, while real phase-3/4 rules retain the empty value. Neither native method models Rust's explicit unavailable/present-empty distinction. Raw native snapshots record both public methods separately. Do not normalize null to Rust Some(empty) or claim these APIs are equivalent.

Rust duplicate attach yields AlreadyAttached; late attach and post-phase-4 status update yield PhaseAlreadyProcessed; update(0) yields InvalidStatus. Exact malformed selectors, collection suffixes, count prefix, union/duplicate forms, embedded NUL and aliases yield UnsupportedSelector. Failures do not silently succeed. A transaction is actually moved through a scoped thread while borrowing non-static local protocol/header storage.

## Verified alias semantics, no invented protocol alias

Separate shared alias-case/rules.conf replaces RESPONSE_STATUS with STATUS and RESPONSE_PROTOCOL with STATUS_LINE in otherwise identical rules. Native and Rust both accept and execute these aliases. BOTH aliases expose decimal response STATUS, not protocol: e.g. apple yields 200 for all four rules; pear phase-3 aliases retain 201, phase-4 aliases expose 204. All 18 common alias snapshots compare equal. Rust host readback explicitly rejects both aliases at this endpoint. That restriction is a distinct host contract, not unsupported SecLang rule handling. aliases-native.stdout / aliases-rust.stdout also record individual load acceptance. No host alias addition was made by this Designer.

## Scope, source/license/advisory assessment and limitations

No dependency changes: Cargo.lock and manifests compare unchanged across endpoints. dependency-source-license.json records locked registry packages, checksums, available cached package license/repository metadata. No newly admitted release and no release-age exception. Native Apache-2.0 LICENSE copied; source identity checked against official local archive and installed runtime. published-advisory-metadata.json uses previously recorded published advisory metadata already present in the pinned repository; descriptions are excluded. No network refresh, exploitation, or vulnerability experiment was performed; metadata may be stale and is NOT an assertion of absence of advisories. Native is reference-only, not a production dependency. cargo audit / cargo deny are optional and were not run.

The delta is safe readback projection and regression assertions, with no project-authored unsafe/FFI edit or identified indirect §6.4 contract change. This observation is not independent Safety evidence for any affected object; if the author expands unsafe/FFI scope it must notify Driver.

No full compatibility proof, full audit/error-log equivalence, response-media/body-limit change, counts, intervention semantics, invalid HTTP validation claim, final PR-head validation, independent merge acceptance, or performance claim. Native built-in diagnostic logs beyond retained rule messages were not redirected into a separate observer. Permanent bilingual regression/Gap documentation remains with the author. The archive contains only sources, data, scripts, locks, text results and metadata, no binaries, target directories or Git databases.
