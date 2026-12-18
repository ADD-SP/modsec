# PUBLIC-CONSTANT-OPERATOR-001

- Category: missing public component binding (not a measured rule-semantic defect).
- Status: implemented; independent confirmation pending. Not closed.
- Task: T-2675.
- Discovery baseline: dd33f44312c7eb75878142b81898e922a3695c55.
- Scope: direct production constant predicates only; no transaction, rule loading,
  detection, official/private fixtures, or official-suite replay used.

The baseline exposes `modsec::operators::StringOperator::NoMatch.evaluate`
but no equivalent constant-true operation. The custom Operator trait and registry
do not instantiate production built-ins. The fresh minimal client now calls
`StringOperator::UnconditionalMatch.evaluate(input, parameter)` directly.
This is not a second verification implementation: every existing production
`MethodOperator::UnconditionalMatch` predicate arm now calls the same private
constant-true primitive as the public component. No rule selection, negation,
transformation, operand expansion, capture, or action behavior changes.

## Evidence and limits

`verification/constant-operators/reproduce.sh` checks the Appendix A archive hash
and the two native component declarations/implementations against that archive,
compiles only a new client, calls the unchanged installed native components,
and compares their raw boolean output with the checked Rust example.
`native-version.txt` records the runtime v3.0.17 identity; pkg-config also
reports 3.0.17. Installed and source-build shared libraries both have SHA-256
`e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0`.
No native patch or instrumentation is used. Upstream headers use `-isystem`
to avoid treating upstream header warnings as client errors.

Fresh inputs: marigold, ceramic bowl, empty, one NUL, iris-NUL-petal,
and one non-UTF-8 byte (0xff). Both outputs for every row are respectively
true and false (`native.raw`, `rust.raw`). Rust additionally tests all 36
input/parameter pairs, reuse, and Send + Sync through the grouped
`label_semantics::constant_operators` regression module. Both predicates
are total/infallible; malformed text has no error path in this byte API.
Existing unconditional rule tests retain invalid-rule/error coverage.
Native constant component constructors take no parameter; the Rust parameter
is ignored, matching those predicates, not a claim about SecLang admission.

No difference was found in these six direct component results. In particular,
direct native NoMatch is false; this does not overturn the distinct public
SecLang fallback recorded in T1539-NOMATCH-PUBLIC-001. No broader compatibility,
official fixture mapping, or independent confirmation is claimed.

## Engineering impact

No dependency, feature, unsafe block/function/impl, FFI binding, native invocation
in production, resource lifetime, or wrapper invariant changes. Direct and
indirect affected project §6.4 object inventory is empty. The native C++ evidence
client is separate from the Rust production library and is never linked into it.
This inventory is not safety clearance for other components.
