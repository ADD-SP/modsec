# T1576 participating author-side native discriminators

This is measured reference evidence, not an independent review or Rust verification.
No repository changes. Prior keyed_union evidence was read but not rerun: its
reverse flag changed header insertion only, not target syntax. This artifact
fills that gap with new literal fruit labels and physical configuration files.

## Observed outputs

`sn/pn/sv/pv` mean MATCHED_VAR_NAME / MATCHED_VARS_NAMES /
MATCHED_VAR / MATCHED_VARS respectively. Both msg and logdata are measured
from public retained `tx.m_rulesMessages`, with rule IDs 15771/15772.

For both-matching transactions, both header insertion directions and repeated
fresh transactions yielded exactly:

| Fixture target order | sn | pn | sv | pv |
| --- | --- | --- | --- | --- |
| union-ab: Kiwi, Papaya | REQUEST_HEADERS:X-Papaya | REQUEST_HEADERS:X-Kiwi | apple | apple |
| union-ba: Papaya, Kiwi | REQUEST_HEADERS:X-Kiwi | REQUEST_HEADERS:X-Papaya | apple | apple |
| triple-abc: Kiwi, Papaya, Mango | REQUEST_HEADERS:X-Mango | REQUEST_HEADERS:X-Kiwi | mango | kiwi |
| triple-cba: Mango, Papaya, Kiwi | REQUEST_HEADERS:X-Kiwi | REQUEST_HEADERS:X-Mango | kiwi | mango |

The lowercase-target union config uses x-kiwi/x-papaya target syntax but
mixed-case X-Kiwi/X-Papaya input header names; actual macro spellings remain
REQUEST_HEADERS:X-Kiwi / REQUEST_HEADERS:X-Papaya, same as union-ab.

All four macros appear directly in the matched rule's actual msg AND logdata.
All four are separately copied into TX within that rule. Next SecAction's
actual msg AND logdata have empty direct macros and retain all four copied
values shown above. No second matching TX rule is used to perturb context.

Only-Kiwi and only-Papaya matching cases have identical singular/plural names
for that matching key and identical singular/plural values (apple for union;
kiwi or papaya for triple). All other present headers have literal value pear.
Miss (all pear) and absence (no headers) produce no 15771 message; 15772 has
all direct macros and TX copies empty. Empty fixture contains only 15772 and
has all fields empty. Each case creates a new transaction against a reused
rules set; both is repeated after miss/absence. Every phase return is 1.

72 fresh transactions across six configs completed (12/config). Actual raw
records and original stderr logs retained, including nondeterministic native
unique IDs. No normalization applied to raw evidence. Build stderr empty;
runtime stderr is expected original logging, not a build/runtime failure.

## Reference source explanation and limits

Archive checksum matches mission reference. Byte comparison of all 920
archive .cc/.h files against local source had zero mismatches. Runtime reports
ModSecurity v3.0.17 (Linux), linked /usr/local/lib/libmodsecurity.so.3.
Environment, configured optional macros, license and published advisory
references from local release CHANGES/SECURITY.md are recorded in environment.txt.
No dependency added or modified. No advisory reproduction/testing performed.

Unmodified source excerpt/line numbers are in source-readback.txt.
RuleWithOperator::updateMatchedVars updates scalar name/value and inserts
matched entries into plural dictionaries. RunTimeString::evaluate evaluates
a macro to a vector then appends only l[0]->getValue(), not a joined list.
AnchoredSetVariable is an unordered_multimap-backed collection whose unkeyed
resolve prepends each iterated value to the result vector. Consequently these
observed plural selections are not proof of a universal first-target semantic.
Changing target syntax changed actual scalar and plural output in these
fixtures; reversing insertion alone did not. Do NOT infer a universal ordering
rule or change singular selection to implement plural projection.
RulesSet resets all four matched variables before a rule; later SecAction
emptiness agrees with this source. TX copies preserve rule-time projections.

No Rust run, implementation changes, independent verification, malformed rules,
keyed plural macro, duplicate headers, transformations, request bodies,
response phases, other containers/toolchains, or cross-version claims.
The native baseline is reused installed reference library; archive source
comparison is not a fresh reproducible rebuild or binary provenance proof.
Only innocuous synthetic offline pass/log and literal assignment fixtures.

## Reproduction

Extract source-only archive; follow COMMANDS.txt from its directory. The
exact inputs reside in consumer.cc and six .conf files; do not reconstruct
fixtures from this prose. Environment and full outcomes included; executable
binary deliberately excluded. Standard public ModSecurity headers and C++17
compiler required. Rust author should load these same physical configs for
paired evidence and permanent regressions as appropriate.
