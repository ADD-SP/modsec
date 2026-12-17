# Bare numeric metadata before a following quoted message

## Scope and source rule

T-2525 addresses the ordinary public #1210 comment #7818262331 reduction,
first measured on `89105382f5db0b13dce2ce136301d980001b1e5e` and reproduced
on assigned baseline `f23f5629d24da2a282ec54f8665e2473288406a8`.
Only offline synthetic pass/log rules, public Engine/Transaction interfaces and
unmodified local ModSecurity 3.0.17 were used. No official or CRS suite,
random campaign, instrumentation, security analysis or external traffic.

The released `src/parser/seclang-scanner.ll` lines 442, 556–557 and 577–578
recognize accuracy/maturity using `FREE_TEXT_QUOTE`. Its longest token is not
bounded by commas, double quotes or physical newlines. An ordinary apostrophe
in a later message stops that numeric token; the remaining quoted label is not
an action and native loading rejects. Quoted numeric operands delimit normally.
This is source framing, not a fruit-label special case or metadata-ID rule.

Production recognition remains generated PEG: complete action entries select
the first bare numeric operand, and a generated free-text boundary recognizer
examines the corresponding physical source suffix. An apostrophe boundary
returns a typed syntax load error before compilation. The previous terminal
apostrophe-free truncation and subsequent-declaration suppression are unchanged.
No dependency, FFI, unsafe contract or public API changes.

## Reproduction and observed results

From the repository root:

```sh
bash verification/numeric-following-message/reproduce.sh /tmp/t2525
python3 verification/numeric-following-message/summarize.py /tmp/t2525
```

`generate.py` saves 140 exact ordinary synthetic inputs, plus two original
repository fixtures preserved verbatim in this directory. Each accepted load
uses three fresh HEAD/GET/HEAD transactions on a reused ruleset. The original
public reduction is `original.conf`. Runtime version, archive checksum, compiler
versions, inherited flag environment and native dynamic linkage are retained.
Raw native and Rust observations are never replaced by normalized output.
Normalization compares admission, retained-rule count and ordered transaction,
rule-ID, message, logdata, accuracy and maturity fields; only nondeterministic
native diagnostic context is excluded. No timing-based equivalence is claimed.
The clients assert/observe request-header completion; no disruptive action is
configured. Native error wording and source columns need not match Rust.

Author baseline matrix: **47/142 agree, 95 differences**. After the correction:
**136/142 agree, 6 differences**. All **89 admission differences** are repaired,
including original reduction, both numeric names/orders, quoted-first/bare-second
prefixes, labels with spaces, following quoted logdata, LF/CRLF/blank lines,
same-line quoted-message boundaries and both historical conflicting fixtures.
Both clients admit 53 configurations after the fix. Quoted pairs retain both
rules/fields; bare apostrophe-free tails retain only the first rule and its
first numeric metadata field, including suffix nolog consumption.

The six remaining configurations (072–074, 087–089) are explicitly **not fixed**:
a quoted first numeric field followed by a terminal bare second field and an
apostrophe-free later rule. Native retains both fields (accuracy 7/maturity 3),
while existing Rust projection retains 7/0 or 0/3. This is also present before
the admission change; see Gap T2525-002. The matrix intentionally keeps these
failures visible, and the summarizer reports them rather than claiming all pass.

## Existing assertion incompatibilities

The original combined fixtures from
`accuracy_maturity_first_action_wins_for_both_loader_paths` and
`descriptive_metadata_names_accept_ascii_case_variants_on_rules_and_actions`
both reject through native public `RulesSet::load`, despite previous Rust
acceptance assertions. Their exact sources are retained as `.conf` files;
a permanent regression now requires rejection. No numeric field/message
expectation was deleted or relaxed: the first test now loads each numeric
projection declaration independently; the case-spelling test quotes its numeric
operands so the later quoted message is a separate native action. Their field,
order, message and case assertions remain. SecAction general source framing
is not implemented by this increment; original combined-source rejection is
also reached through its later conditional rule.

## Safety impact and limits

Author direct/indirect affected project-written unsafe-object inventory: none.
Changes are safe parsing and an earlier syntax error. Rejected declarations
cannot introduce a new transaction path; accepted source behavior and existing
native detector/header bridge input ownership, length, lifetime and index
contracts are unchanged. No modifications to detector.rs, header_bridge.rs,
build scripts, C/C++ bridge code or dependencies. This is an impact inventory,
not independent Safety clearance or a proof about unrelated unsafe code.

Bounded to ordinary bare numeric operands and ordinary quoted fruit text in
one physical source document. Not general scanner parity, arbitrary residual
scanner states, escaped-apostrophe/backslash completeness, Include/composed
provenance, SecAction/default numeric framing, full metadata projection, or
full engine compatibility. The unrelated six field mismatches remain open.
Independent integrated verification is required before closing T2525-001.
