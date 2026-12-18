# CONSTANT-TAIL-001 — quoted constant operator tails

- Category: semantic difference (SecLang operator selection).
- Status: corrected; independent confirmation pending. Not closed.
- Task: T-2696.
- Discovery and reproduced baseline: `fe6c832352647d388fe378bfca5f8def82a48df1`
  (also the verified T-2695 checkout SHA).
- Scope: quoted `@unconditionalMatch` on REQUEST_METHOD with an ordinary
  nonempty tail, its negation, no-argument/space-only controls and `@noMatch`
  controls. Direct constant predicate API remains unchanged.

## Fresh public evidence

`verification/constant-tail/` contains the exact shared fixtures, a new native
public API client, pristine native stdout/stderr and baseline Rust stdout.
`crates/modsec/examples/constant_tail.rs` is the matching Rust public client.
Run `verification/constant-tail/reproduce.sh` from a clean checkout. It verifies
Appendix A's archive hash, scanner/parser and constant predicate source identity,
installed/source-build library identity, pkg-config 3.0.17 and compares both
clients' load, ordered message and phase/intervention results. Native stderr
also records runtime `ModSecurity v3.0.17 (Linux)` and original log messages.
No instrumentation, source modification, external traffic or suite archive used.

For GET, POST, GET as independent transactions using each loaded ruleset:

| Operand | Native selection/action and phase-2 TX readback |
| --- | --- |
| `@unconditionalMatch marigold` | no selection; `initial` |
| `!@unconditionalMatch marigold` | selected; `selected-readback` |
| `@unconditionalMatch` or one trailing space | selected; `selected-readback` |
| `!@unconditionalMatch` | no selection; `initial` |
| `@noMatch marigold` | no selection; `initial` |
| `!@noMatch marigold` | selected; `selected-readback` |
| `@unconditionalMatch marigold[` | load rejected (invalid implicit regex) |

All accepted native cases return 1 for request header/body processing and have
no intervention. Baseline Rust instead selects the ordinary positive tail
(`tail.before.raw`); the permanent tests also preserve the negated reproducer
and malformed-pattern load rejection. Later rules read TX state rather than
inferring success from an unchanged HTTP status.

## Root cause and correction

The native quoted parameterless scanner token requires its closing quote after
optional ASCII spaces. With an ordinary argument it does not bind that token:
the entire operand is an implicit Rx pattern. Native original logs name `Rx`
with parameter `@unconditionalMatch marigold` for the negated reproducer.
Rust previously split the name and silently ignored the tail. Lower this
nonempty-tail spelling to the existing implicit-regex path, retaining the whole
operand and negation. The existing noMatch fallback is unchanged. Parameterless
existing tests now spell their intended constant predicate without an ignored
argument; assertions are retained. New grouped tests distinguish those controls
from real tails. No hardcoded IDs/labels or duplicate predicate implementation.

Direct `StringOperator::UnconditionalMatch` still ignores its parameter, and
`NoMatch` still returns false; their existing byte-boundary tests are retained.
This is not a claim about other parameterless operator families, unquoted
operands, arbitrary whitespace, regex-resource failures, audit/persistence or
full compatibility. Independent confirmation is explicitly pending.

## Engineering impact

No dependency, feature, project unsafe block/function/impl or native wrapper
changes. Existing safe `regex::Regex::new_with_match_limit` and evaluation paths
are newly selected for these operands, indirectly reaching third-party PCRE2
FFI. No project-written unsafe object or FFI contract/invariant is changed or
indirectly affected: project §6.4 object inventory is empty. The validation-only
C++ client never links into production. Driver notified; this is an inventory,
not safety clearance. Exact-head checks and inventory are recorded on the PR.
