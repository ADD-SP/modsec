# SEVERITY-DEFAULT-001: SecDefaultAction severity execution effects

- Category: missing supported action; status: implementation and self-tests added, independent verification pending.
- Scope: phase-local severity action for benign matching `SecRule`/`SecAction`, retained `RuleMessage` severity, and later `HIGHEST_SEVERITY` readback. Does not claim general severity compatibility.
- Discovered: T-1402 native C++17 public API paired study, 2026-12-16.

## Original and minimal input

The captured original physical fixture `configs/rule-default-4-explicit-6.conf` from native evidence artifact `3707efd1-62e3-458d-affb-a455b1e019d8` (SHA-256 `7324621bacd28ba7c6d42abe43631167fcc6a40139ae9b998e9b07450ce8ca16`) is:

```apache
SecRuleEngine On
SecDefaultAction "phase:1,pass,log,severity:4"
SecRule REQUEST_URI "@streq /apple" "id:48101,phase:1,pass,log,msg:'apple-subject',severity:6"
SecRule HIGHEST_SEVERITY "@unconditionalMatch" "id:48109,phase:2,pass,log,msg:'apple-readback',logdata:'apple-high=%{HIGHEST_SEVERITY}'"
```

Minimal discriminating case (same rules/configuration, labels shortened):

```apache
SecRuleEngine On
SecDefaultAction "phase:1,pass,log,severity:4"
SecRule REQUEST_URI "@streq /apple" "id:1,phase:1,pass,log,msg:'apple',severity:6"
SecRule HIGHEST_SEVERITY "@unconditionalMatch" "id:2,phase:2,pass,log,msg:'readback',logdata:'high=%{HIGHEST_SEVERITY}'"
```

## Native evidence

Unmodified public v3.0.17 only. Native source tar SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`; evidence records byte-identical 487 source/header/grammar files and installed-library identity, runtime/pkg-config 3.0.17. Public C++17 client, actual configs, environment, command, raw stdout, stderr, release/license/provenance are in the artifact above. Command: `g++ -std=c++17 -Wall -Wextra -Werror client.cpp $(pkg-config --cflags --libs modsecurity) -o client; ./client configs/rule-default-4-explicit-6.conf`. Client uses ordinary public `m_rulesMessages` and public message fields; no callback, sink, extension, internal state, instrumentation, or source modification. Each fixture was loaded once and three distinct local synthetic GET transactions `/apple`, `/pear`, `/apple` were run.

Observed original fixture: `/apple` subject message id 48101 retained severity 6; following phase-2 readback id 48109 had `apple-high=4`. `/pear` had no id 48101 and readback `apple-high=255`. Fresh third `/apple` repeated first. Thus default severity contributes independently to execution state even when explicit message severity is higher; it does not overwrite that explicit retained severity. The explicit lower severity 2 case yielded retained 2 and readback 2. Default-only yielded retained 4/readback 4. With neither default nor explicit, retained severity is native 0 while `HIGHEST_SEVERITY` remains 255. Explicit 2/6 without default yields corresponding retained/highest values 2/2 and 6/6. SecAction is unconditional, so it executes on each URI; captured matrix and separate rule-only fixtures disambiguate match control.

Native accepts names (including lowercase), quoted names/numbers, and numeric 8; rejects `-1`, `4.0`, and `apple`. The complete 39-config matrix and evidence are archived. Declaration after the subject is also covered. Phase-boundary fixtures use explicit phase-2 readers and phase-1/3 subjects; phase-2 readback verifies the ordering. The native client does not read internal transaction state; it observes `HIGHEST_SEVERITY` only through later rule interpolation.

## Rust implementation and self-test

Implementation at PR head `71c609789a0362a76781c4a8e69c896f41813269` accepts named and nonnegative integer forms, keeps default severity separate from `RULE:severity`, applies it to execution-state reduction, and retains explicit rule-message severity in preference to inherited severity. Permanent KATs include the exact original configuration with fresh/nonmatch requests, SecAction, and invalid forms. Commands/outcomes: `cargo test -p modsec --test rule_messages --locked` passed 81 tests on the implementation before the final test-only commit; `cargo test -p modsec --lib --locked` passed 251 tests at checkpoint `f4b88517842a99ea4090aa6513831cd5ed3e0807`; `cargo test --workspace --locked` passed at that same checkpoint (includes §2.1 coverage); fresh `CARGO_TARGET_DIR=/tmp/severity-target RUSTFLAGS="-D warnings" cargo build --workspace --locked` passed there; `cargo clippy --workspace --all-targets --locked -- -D warnings` passed there; `cargo +nightly fmt --all -- --check` passed at `71c609789a0362a76781c4a8e69c896f41813269`. At final head `69acf77850d78b109278caff8fd21c58c539ca28`, `cargo test --workspace --locked` passed, `cargo clippy --workspace --all-targets --locked -- -D warnings` passed, and `cargo +nightly fmt --all -- --check` passed. The clean warning-denying workspace build was run at `f4b88517842a99ea4090aa6513831cd5ed3e0807`; since then only test and evidence/documentation files changed, not production source. The dedicated 81-test rule_messages target passed at final head. Independent reviewer confirmation remains pending. Independent reviewer confirmation remains pending. Native oracle work was performed by a collaborating agent, not independent Rust verification.

## Limits

No claim about phases or SecAction beyond the captured fixtures, severity ranges outside measured forms, logged-vs-unlogged messages, RULE metadata behavior in native, or full transaction state. The C++ retained message's absent severity projects integer zero; the Rust public representation uses `None`. No external traffic, production libmodsecurity, processors, or custom sink were used.
