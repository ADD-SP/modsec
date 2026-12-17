# Public source crosswalk: PR #1029 comment 7793501680

Source: [ADD-SP/modsec PR #1029, comment 7793501680](https://github.com/ADD-SP/modsec/pull/1029#issuecomment-7793501680), titled “Independent fixed-main comparison after #1029 (T-2123)”. The complete public comment body is retained at [`evidence/evidence/public-7793501680.md`](evidence/evidence/public-7793501680.md). It is 7,027 characters from `read_discussion`; the retained file is those same characters plus the repository's final LF (7,028 bytes). The retained-file SHA-256 is `cf62b4af1373530cf4b87209fd0d808afa127a197ca853d0bbcc4e7c687cdbb0`.

The exact same full-comment copy previously nested inside `paired-1f06/evidence/` has been removed to avoid implying that the entire fixed-main comparison is the paired-1f06 counterexample fixture. The canonical full public source remains retained at the path above; this index provides the exact excerpt and separates it from reconstructed fixture material.

## Exact bounded excerpt and interpretation

The relevant text is the full paragraph at source body line 35 (not an inferred summary):

> Positive **chained multiMatch** neighbor: all18 Rust rows identical to BEFORE, but **13/18 differ**. Single Guava with absent final gate gives native two parent success logs/n2, Rust no parent logs/n1; both child1. These are preexisting effect/log differences outside the repaired nonchain path, not passes or newly attributed regressions.

This is an independently measured fixed-main report after #1029. It explicitly labels the chained case as a neighbor/outside the repaired non-chain path and reports it as a pre-existing difference, not a passing compatibility result and not a regression attributed to #1029. It is the public provenance for retaining the interior/chain-related witness as an open gap; it does not claim that PR #1056 fixed that behavior.

## What the public excerpt does and does not provide

The paragraph gives the bounded observation: one single-Guava case, absent final gate, native two parent success logs and `n2`, Rust no parent logs and `n1`, with one child execution; it also reports 13/18 differing Rust rows and says those rows matched BEFORE. The encompassing report supplies context and states its complete source-only evidence artifact and exact integrated-main endpoints.

The public comment does **not** publish the exact original physical rule-file bytes or the exact input-file bytes for that single-Guava witness in the quoted paragraph. Those fixture details are therefore not represented here as source-verified originals. Where the later PR #1056 evidence uses a synthetic fixture to exercise the behavior, that fixture is reconstructed from the public behavioral description and is explicitly labeled reconstructed; it is not asserted to be the original #1029 test input. See [`../REPORT.md`](../REPORT.md) for the later paired bundle's production endpoint and limitations. In particular, the 13/18 fixed-main comparison is distinct evidence from the PR #1056 AFTER observations and must not be conflated with them.
