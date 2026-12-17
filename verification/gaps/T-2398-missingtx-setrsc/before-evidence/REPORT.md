# T-2398 participating-designer paired evidence (BEFORE)

Author-side evidence measured by agent-5677; NOT independent verification, review, Safety, acceptance, or proof of general compatibility. Product code untouched. Local finite ordinary synthetic fruit pass/log only; no traffic, persistent backend, intervention calls, corpus/suite/scenario execution, instrumentation or security research.

## Endpoints and public provenance

Task `workspace.base`, actual primary and disposable BEFORE checkout: `de516a4165b55c4f19f0bf729af8c266124c3e75`. Verified using get_task and git rev-parse. Clone uses `git clone --shared --no-checkout /workspace /tmp/T2398-pairs/before-src` and detached checkout of that SHA. It contains no initial product modifications. Client source is copied as a temporary example; product files are not edited. Cargo.lock is unchanged and retained. Build cache reused; clean **source checkout**, not uncached compilation.

Read #1137 using read_discussion, all six entries, next_offset=null. Full public comment 7806366295 is retained in `public-comment-7806366295.txt` (UTF-8 SHA256 43c707af46fac5d9b9c0467a59c947d6c6d12f78597d68cbf8b801b0d551188e). Its sole Apache fenced block, **case-reduced.conf**, is extracted verbatim as `public-case-reduced.conf`; `public-extract.sha256` hashes the block including its final newline. Source extraction was asserted equal to the full public comment substring, not copied from a private artifact. This is a currently passing adjacent case-label control, not a new case-only failure claim.

The public comment does **not** fence or fully specify historical missingtx-reduced.conf. Our same-named file is an explicitly labelled reconstruction of the specified action `setrsc:%{TX.unsetfruit}`, POST `RESOURCE.rind=medlar`, direct predicate, exact 937303 payload `RESOURCE:::::rind|medlar|medlar`, and phase2 937304 payload `medlar`. Unspecified historical bytes include first two IDs, source whitespace/quoting, message text, first action's full action list, exact field-macro choice, and other configuration. These are filled with ordinary local choices, not claimed recovered historical bytes. The public seven-method/URI sequence is reused exactly; requests' Host/Content-Length and response values follow the public setup narrative. Native processURI gets URI, method, version in that order. Client REQUEST_URI/method witnesses distinguish reversed adapter arguments.

## Shared inputs and observations

Final 17 configs and one cases.tsv are shared physical files under `/tmp/T2398-pairs/evidence`, consumed sequentially by both separately source-compiled clients. Each configuration creates fresh rules/store, then seven fresh transactions in GET,POST,GET,PUT,GET,HEAD,POST order, reusing its rules/store only within that sequence. `inputs.*.sha256` and `physical.*.txt` prove input bytes/device/inode unchanged during the final pair. These exact files are preserved for AFTER, no fixture reconstruction planned. Shared file/inode continuity is **new local measurement continuity**, not historical-comment continuity.

Request HTTP/1.1, Host fruit.invalid, Content-Length0, empty body; response200 HTTP/1.1, Content-Type text/plain, Content-Length5, body fruit. Phases1-5 invoked in order; stop Rust transaction after any phase error and keep its already emitted messages. No subsequent phases claimed for failed transactions. Native public phase integer and Rust Outcome/error are retained raw. Comparison maps native1 and Rust Ok(Continue) only to `complete`; it is not an outcome oracle by itself. Public messages are observed from `tx.m_rulesMessages` and `tx.messages()` plus `message_logdata_bytes`. All rule IDs, message labels, logdata and ordered transaction associations are compared exactly. Rule IDs/configurations identify message phase (not inferred from final output timing). Native phase4 callback returns1 but has no phase4 messages under this configuration; no claim of phase4 rule execution. We do not normalize away message values or order. Error wording is not required to match. Rust HOST records are extra Rust-only key/TX API observations, not falsely paired with a native exact-key getter.

## Actual BEFORE results

17 loads per engine; native15 accepted and Rust14 accepted. Native105 transactions /525 successful phase returns /675 ordered messages. Rust98 transactions /266 phase records, of which56 are phase1 State(InvalidCollectionKey), /357 messages. Missing later phases are NOT counted as successful. Source builds passed separately (native C++17 pkg-config modsecurity; Rust locked example). Build logs retained; no Rust test/Clippy/fmt/workspace/Safety checks run or claimed by this designer.

Eight configs compare equal after normalization: `unbound`, `named`, `altered`, `initcol`, `named-reselect`, `public-case-reduced`, and two load-reject controls `quoted-empty`/`no-argument`. They provide six accepted configs /42 transactions /280 ordered messages per engine with exact agreement. This includes #1097 initcol and #1147 case control without asserting universal coverage.

Eight runtime-empty configs all load both and fail at Rust phase1 for every transaction: `missingtx-reduced`, `missing`, `computedempty`, `bound-before`, `bound-after-only`, `empty-reselect`, `bound-after`, `bound-computed` (56 Rust errors total). Native completes all phases:

- Reconstructed POST937303: `RESOURCE:::::rind|medlar|medlar`; phase2 937304 `medlar`. Following GET sees medlar. Fresh initial GET has no fruit match.
- `computedempty` sets TX.emptyfruit by expansion of a missing ordinary TX member and selects its resulting empty value. Native matches the missing-member behavior; this is not a literal-empty syntax claim.
- `bound-before`: select quinceCrate first, then empty computed key, then write. POST singular identity is `RESOURCE:::::rind` (not quinceCrate). Later GET named preselection is empty while empty selection retrieves medlar.
- `bound-after-only`: named POST writes medlar and salak, pre-empty message `medlar|medlar|salak||`. Empty selection (with no second write) yields phase2 `||||`, no medlar predicate. Next GET named pre-empty still sees medlar, empty still sees empty. Not no-op and not erasure of named data.
- `empty-reselect`: named POST writes medlar, select empty and observe empty, write salak there, reselect named and match `RESOURCE:quinceCrate::::rind|medlar|medlar|medlar`. Subsequent GET empty record still has salak, and named medlar is restored. Empty selection addresses a separate unnamed persistent-in-this-memory-store record; this describes observables, not native internal layout.
- Altered mulberryBasket spelling, kernel/salak, wrong-value and missing-member negatives, saved-name/value TX predicates, and phase2/3/5 readback distinguish value/name/association. TX witnesses don't leak to the fresh first GET. PUT changes rind to damson; subsequent GET actually observes it.

Adjacent separately disclosed syntax mismatch: unquoted `setrsc:` ACCEPTS native (all seven transactions complete, no messages) but REJECTS Rust at load. Quoted `setrsc:''` and bare `setrsc` reject BOTH. Do not conflate these three spellings or count the adjacent mismatch as compatible. No claim about effects of the native accepted unquoted action beyond this measured minimal configuration. Author/Driver notified; original task runtime scope need not silently broaden to fix this syntax gap.

`assertions.json`: 53/53 assertions satisfied, including positive/negative controls, known baseline mismatch and separately documented unquoted-colon mismatch. **Assertion satisfaction is not compatibility**; `comparison.json` reports exact equality separately.

## Reproduction and limitations

Extract the source-only archive, obtain a fresh disposable checkout at the exact BEFORE SHA, then run:

```
bash evidence/reproduce.sh /path/to/disposable-checkout /tmp/new-t2398-output
python3 evidence/compare.py /tmp/new-t2398-output
python3 evidence/assertions.py /tmp/new-t2398-output before
```

The script compiles BOTH sources, uses all shared configs in configs.txt, writes endpoint and raw stdout/stderr, records input hashes/inodes before and after, and compares them. It leaves binaries outside this source-only archive. Inherited Cargo settings are retained; no RUSTFLAGS override, cargo clean, network traffic or reference edits. Archive includes commands, sources, configs, Cargo.lock, versions (allowlisted only), raw data, normalized data and assertions. Native stderr has original nondeterministic warning records with rule/URI association retained; semantic normalized comparison uses ordered public message records (not those duplicate warning renderings). No full process environment/cache settings archived.

Installed runtime whoAmI v3.0.17, pkg-config3.0.17; AppendixA source-archive hash matches and installed lib bytes equal supplied reference build tree. No independent rebuild of reference claimed. Neither audit/error sink files, expiry/deletion, restart/concurrency, arbitrary macros, other namespaces/actions, chain/capture/multiMatch nor complete public API parity are covered. No contradictory prior regression identified by this designer; existing regressions are author's responsibility. No implementation, test weakening or product commits by designer.

The first fixture-development run had duplicate IDs in some new controls and invalid direct empty setvar syntax; those are adapter/input-development failures, corrected to unique IDs and computed macro-empty before the final reported run. They are not compatibility failures or counted cases. An intermediate corrected run preceded two additional discriminating controls; only the final full matrix is counted here. Failed exact-source AFTER access is not an AFTER measurement.
