# Bootstrap validation record

This record tracks checks deferred under mission section 7.4 for bootstrap infrastructure. Deferred does not mean passed. This infrastructure-only change introduces no engine or runtime implementation, public API, or dependencies; it does include a documentation-only Rust crate root.

## Change under record

- PR: #15
- Commit SHA: `0e8f3f85a6dfd6cdaf0885f01fe527b89f159631` (infrastructure snapshot; this record update is a later commit)
- Original validation level: comprehensive (the verification tool infrastructure is not yet available)
- Reason: the independent differential harnesses and syntax-based generators required for random compatibility verification have not been implemented or independently reviewed. No such checks were run or marked as passed here.

## Executed checks

| Check | Result | Evidence |
| --- | --- | --- |
| `cargo check --workspace --locked` | Passed | Completed on the recorded snapshot with stable Rust 1.100.1 / Cargo 1.100.1. |
| `cargo test --workspace --locked` | Passed | Completed on the recorded snapshot; there are currently no tests. |
| `cargo +nightly fmt --all -- --check` | Passed | Completed on the recorded snapshot. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Passed | Completed on the recorded snapshot. |
| `cargo metadata --no-deps --locked --format-version 1` | Passed | Completed on the recorded snapshot. |
| Bilingual documentation link/content review | Passed | Manually checked equivalent setup/build instructions and reciprocal language links. |

## Deferred checks

| Missing verification | Original requirement | Reason and required tools |
| --- | --- | --- |
| 1,000,000-case comprehensive differential validation (section 5.5) | Compare generated rules and applicable transaction behavior against ModSecurity v3.0.17 using a new seed; count only distinct cases with reliable completed comparisons. | The PR's original validation level is comprehensive. No independently reviewed grammar generator(s) or differential runner exists yet. Requires those tools and the official reference environment. |
| Full official and CRS compatibility suites | Sections 5.2–5.4 | No engine or reviewed adapters/harnesses exist yet. |
| Formal compatibility conclusion | Sections 5.1–5.4 | No compatibility comparison was performed; local build checks do not establish compatibility. Requires the reference implementation, engine, and reviewed comparison tools. |
| Independent review and merger decision | Section 7.3 | Must be performed by independent roles before merge; not deferrable. |
| Unsafe-specialist validation | Section 2.2 | No unsafe code is introduced by this change; if affected, this requirement is never deferrable. |

When verification tooling is independently reviewed and usable, schedule an independent verifier to run the deferred checks against the exact recorded commit, retain tool versions and evidence, and update this record and the original PR. Any failures require a linked repair task and independent re-verification; pending items must not be represented as passing.
