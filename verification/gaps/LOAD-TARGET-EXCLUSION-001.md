# Load-time target updates: bounded exclusions

Task T-2816; rapid iteration. **Partial repair, independent review/reverification pending; no Gap is self-closed.**

## Records and originals

- **REG-UPDATE-ID-ARGS-NAMES-EXCLUSION-001**: preserve the existing T-2809 root. Discovered on 0a1c81b1e6cbbc8f566abda5b7425314db16345e, published source evidence 11b8dc01bf9433c8cfb14690ad08a3793e75229b (#1360). Original unmodified v3.0.17 config-update-target-by-id.json ordinal 4 loads in both engines; native status 200 versus Rust 403. The minimized input is GET /?xxxyyy=value with rules below. T2809-minimized-source.tar.gz preserves the contributor's original programs, manifest, input and paired raw output (artifact 585470ef-12ab-49d6-b011-176548d9dbf6; SHA256 e9defd8c771985c4f8090ca0227860d3fea3782728e99c21b2cdbda693699ad6). The complete original upstream JSON is retained unchanged as original-config-update-target-by-id.json.
- **LOAD-TARGET-EXCLUSION-001**: missing functionality on be2847dcc4b1294b7461e124f4f28122ef41f6be. Native accepts ByTag/ByMsg literal collection exclusions and suppresses matching orchard candidates; Rust rejects them before execution. Id/Tag/Msg exact, whole-family, lists and no-update controls, raw original Rust output and initial native output are retained under LOAD-TARGET-EXCLUSION-001/. Fix is bounded to literal exclusion-only metadata lists; native-confirmed regex metadata exclusions remain unsupported.
- **TAG-UPDATE-COMPILED-EXCLUSION-001**: tag positive additions discarded precompiled exclusions. Preserve existing compiled state and append positioned targets instead. Permanent regression covers ordinary original exclusions and ById regex exceptions combined with a later tag addition.

~~~apache
SecRuleEngine On
SecRuleUpdateTargetById 1 "!ARGS:/xxx/"
SecRule ARGS_NAMES "@contains yyy" "id:1,phase:2,deny,status:403"
~~~

## Root cause and design

Native src/variables/variable.h, Variables::contains(VariableValue*), matches a regex exception against the candidate key without comparing collection identity. Literal exceptions instead compare full collection-qualified names. The Rust collection IR previously constrained both to the same family.

Retain ordinary family-local selector semantics. Record ById load-time regex exceptions in a separate immutable compiled list; apply its caseless name match only to positively selected collection candidates. Existing inline PCRE options override the default. This does not change positive selector positions or update provenance. Legacy scalar/counter/custom-provider filtering and chains remain out of scope.

Metadata literal exclusions are validated even without a matching rule. After all positive updates, apply them to matched simple RequestVariables conditions through the existing positioned collection IR. This preserves the final union and prior target compilation. Unsupported matched representations return typed Unsupported load errors; malformed lists still fail parsing. No fixture ID or content is recognized by production code.

## Boundaries and non-claims

Metadata regex, mixed lists, count/name-family additions, chains, dynamic metadata and generic scalar target modification remain open. ById numeric/framing grammar is unchanged. This work is distinct from runtime ctl #1350, GEO #1355 and appended ARGS #1345. Shared compiled selector code affects selection only; it does not change transaction ownership, native operator implementations or production dependencies.

An ordinary malformed regex control (!ARGS:/[/) terminated the installed native process with SIGSEGV for Id/Tag/Msg during the initial loading checks. The fixture and empty native stdout blocks are retained; shell reported segmentation faults. No diagnosis, crash investigation, instrumentation or further malformed-regex native execution was performed. This is **not** evidence of native rejection parity. The valid-pattern metadata controls load and suppress candidates natively but remain explicit Rust Unsupported cases. They are not included in a parity claim.

The initial family readback follower was placed in phase 4 while response-body access was off; neither engine ran it. The final synthetic family fixtures place that follower in phase 3, after the target rule, and assert its execution. This corrects our own fixture, not any upstream input or expectation.

## Evidence and regressions

Environment: pristine /opt/modsecurity-3.0.17 and installed /usr/local ModSecurity v3.0.17; archive digest and compiler versions in environment.txt. No official source/input/expectation edits, instrumentation, hooks or external traffic. Both public-API clients use identical inert query/form/header/cookie/response inputs and two fresh sequential transactions per rule set. Raw native stderr retains nondeterministic transaction IDs; no log-normalized equivalence is asserted.

Permanent module: crates/modsec/tests/target_update_group/metadata_exclusions.rs, grouped under the existing target_update test binary. It covers original reduced counterexample, nonmatching control, source order, repeated fresh transactions, collection-wide/literal/list exclusions, unrelated rules, positive additions, scalar survival, malformed and unsupported forms, and six family fixture matrices. Existing ById/addition regressions remain.

Reproduction commands and current result summary are retained in LOAD-TARGET-EXCLUSION-001/README.md. Ordinary tests and self-comparison do not replace independent review, Safety evidence, integrated verification or Gap closure.
