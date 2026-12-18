# SecAction numeric framing: discriminating error controls

## Scope and method

Follow-up to PR #1277 blockers 7826784921, 6403263286 and 6403316654.
No additional production change. The earlier unsupported-action regression is
preserved as a general rejection control; it does not discriminate the fix.
Two new tests remain in the existing library test module, not new test binaries.

Before publication, two disposable worktrees were compared at otherwise identical
source: `35e4cc567d9d796e1dcb143f979373244d3ba5dc`, including the new permanent
assertions. The `without` control disables only the SecAction truncation block;
the shared scanner, compiler and tests are unchanged. Exact control diff and raw
observations are retained with this report. Commands:

```sh
bash verification/secaction-numeric-framing/reproduce.sh /tmp/t2651-confirmed
# Per-worktree permanent assertions:
cargo test -p modsec --lib secaction_numeric_framing_tests::numeric_framing --locked
```

The checked-in reproduction program invokes ordinary public config-loading APIs
only. Inputs contain inert pass/message/numeric/ID metadata, no hooks, external
traffic or detector operators. Native source/library are unmodified: runtime and
pkg-config both report 3.0.17; released tarball SHA-256 is
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Build uses `c++ native.cpp $(pkg-config --cflags --libs modsecurity)` and inherited
Cargo settings with locked dependencies. Rust/cargo 1.100.1; nightly rustfmt
1.12.0-nightly (cb1dc3302d 2026-12-11). No environment dump was captured.

## Actual typed loading measurements

Each full `.conf` input is retained beside this report. Error inputs end with
`accuracy:2147483648,id:` or `maturity:-2147483649,id:`. Boundary inputs use
`accuracy:2147483647,id:pear` or `maturity:-2147483648,id:pear`.

| Input | Without production delta | With production delta | Unmodified native |
|---|---|---|---|
| error-accuracy | Syntax, line 2, **action_list_cause=Some**, incomplete `id` at byte 57 | Syntax, line 2, **action_list_cause=None**, invalid accuracy | reject: Accuracy input `2147483648,id:` is not a number |
| error-maturity | Syntax, line 2, **action_list_cause=Some**, incomplete `id` at byte 58 | Syntax, line 2, **action_list_cause=None**, invalid maturity | reject: Maturity input `-2147483649,id:` is not a number |
| boundary-accuracy | Syntax, line 2, **rule_id_cause=Some(InvalidDigit)** | accept | accept (load=1) |
| boundary-maturity | Syntax, line 2, **rule_id_cause=Some(InvalidDigit)** | accept | accept (load=1) |

All other typed causes are absent. Negative inputs discriminate the **error
path**, not acceptance: neither engine should accept the out-of-range operand.
The permanent error assertion fails without the delta specifically because the
public typed action-list cause is present, and passes with it because lowering
reaches numeric semantic validation instead. Boundary controls additionally
prove the admission difference, preventing a generic rejection from masquerading
as correct framing. Native reports the entire swallowed operand in its number
error; diagnostic wording need not match Rust. Native boundary transaction
checks through the existing public client also retained `pear`, ID 265106 and
accuracy 2147483647 / maturity -2147483648 for HEAD/GET/HEAD.

## Reachability and permanent assertions

`numeric_framing_reports_operand_error_not_swallowed_suffix_syntax` explicitly
asserts successful `statement::parse_action`, a recognized terminal numeric
boundary, and no apostrophe after it. It also checks that the original action
payload fails ordinary action-list parsing while the truncated payload parses.
Thus the initial statement recognition cannot be the failure under test.
`Engine::load` then enters the changed SecAction branch, truncates the swallowed
`,id:` suffix, successfully parses the resulting action list, and rejects the
retained numeric operand via `parse_stoi_prefix`. It checks the public Syntax
category, physical line, absence of both typed list/ID causes and numeric error
context. No private instrumentation or altered reference code is used.

`numeric_framing_consumes_invalid_id_suffix_but_retains_numeric_boundary`
asserts successful load and retained message/ID/numeric metadata at both signed
32-bit limits. The original success and unrelated unsupported-action assertions
are preserved. Production review found no additional bug within this bounded
apostrophe-free same-action-list change; this is not an assertion about arbitrary
cross-document framing, quoted boundaries or all 46 residual cases. T2531-001
remains open with independent verification pending. No dependency, unsafe, FFI
or public API changes; no affected unsafe objects introduced by this follow-up.

## Check scope

- Targeted normal/boundary/error tests at source-equivalent `35e4cc567`: 4 passed.
- Paired permanent discriminator subset: with delta 2 passed; without delta
  2 failed at the intended typed-cause/admission assertions (expected control).
- Nightly formatting after initial formatting-only failure: fixed, then passed.
- Additional locked regression, Clippy and clean-build receipts are recorded on
  the PR separately; these results do not imply a workspace acceptance run.
