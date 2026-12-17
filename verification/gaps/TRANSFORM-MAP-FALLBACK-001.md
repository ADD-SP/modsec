# TRANSFORM-MAP-FALLBACK-001 — configured ordinary scalar fallback

- Category: semantic difference, not established as a regression.
- Status: fixed in this delivery; pending independent review/integrated verification,
  not closed by author evidence.
- Task: T-2484 (FAST). Original public report: PR #1184 comment 7815768338.
- Discovery SHA: `de45ff5ff23aee28dd43833e6a4c54fee5f00397` (reported independent
  integration observation). Author reproduction baseline:
  `6fb0fd28dc78ca1c6f2b098913a84cd269dc5297` (actual assigned checkout).
- Scope: pure public `urlDecodeUni` conversion with an explicit synthetic map;
  preserve configured-entry precedence, default conversion, malformed/short
  ordinary input and empty/plain input. No corpus or detector evaluation.

## Exact counterexample and retained observations

The complete input and reduced counterexample are both permanent regression
cases. Map bytes: `1252\n1242:51 ff34:5a\n` (literal LF at each `\n`).

| Input | Official v3.0.17 | Rust baseline | Rust fixed |
|---|---|---|---|
| `%u2363` | `63` | `257532333633` | `63` |
| `%u1242+%uFF34+%u2363` | `51205a2063` | `51205a20257532333633` | `51205a2063` |

Outputs are lossless hexadecimal bytes, not text normalization. The original
input already is reduced to one conversion unit in the first row. All source,
map bytes and raw observations are under
[`TRANSFORM-MAP-FALLBACK-001/`](TRANSFORM-MAP-FALLBACK-001/):
`native.cc`, `probe.rs`, `ordinary.map`, `native.stdout`, `native.stderr`,
`rust-before.stdout`, `rust-after.stdout`, `regression-before.txt`, and
`environment.txt`. Nine ordered cases each run with and without a map (18
observations per side). The native caller only loads the map directive into an
otherwise empty ruleset for conversion context; no rule or transaction phase
executes. The no-map call uses a null conversion context. Rust uses only
`UnicodeMap::parse`, `apply_transformations_with_map` and `apply_transformations`.

## Root cause, design and assertion conflict

Rust's configured missing-entry branch retained all six encoded bytes rather
than applying the existing default low-byte/fullwidth fallback. Released source
`src/actions/transformations/url_decode_uni.cc` first attempts the configured
entry; `hmap == -1` falls through to low-byte conversion and the fullwidth ASCII
adjustment. This path is the same whether there is no map or an entry is absent.
The installed, unmodified release confirms the ordinary counterexample and
variants. No reference instrumentation or modification was used.

The fix selects a present map entry first, otherwise reuses one default branch.
It is not keyed to test data, code page, IDs or filenames. Existing default-map
initialization and explicit entries (including zero bytes) are unchanged.

The pre-existing `configured_decode_distinguishes_unmapped_nul_and_punctuation`
assertion expected `\0.%u1234`. That expectation conflicts with the released
missing-entry fallback, which yields low byte `34` (ASCII `4`) for `%u1234`.
The assertion is retained and corrected to `\0.4`; its input, mapped NUL and
mapped punctuation checks remain intact. This existing composite input was not
newly submitted to the reference caller: native measurements here are restricted
to ordinary letters, spaces and malformed/short ordinary conversion text.
The source branch establishes the broader fallback; the exact new regression
independently distinguishes old and fixed behavior. No assertions were removed
or weakened, and no corpus records were imported.

## Reproduction and coverage

From the repository root in the Appendix A image:

```sh
bash verification/gaps/TRANSFORM-MAP-FALLBACK-001/reproduce.sh
cargo test -p modsec --lib --locked configured_decode_ordinary_unmapped_scalars_use_default_fallback
cargo test -p modsec --lib --locked unicode_map_loader_tests
```

`reproduce.sh` compiles the reference client against installed `/usr/local`
v3.0.17 and a temporary Rust public-API example against this checkout, preserves
stdout/stderr under `/tmp/scalar-map-reproduction`, and diffs the entire outputs.
The temporary example is removed on exit. At the baseline it produces the
recorded mismatch; after the fix all 18 observations match. An initial direct
`rustc --extern` caller build could not resolve dependencies in this image's
artifact layout (E0463); no result was credited to that failed attempt. The
Cargo public-client build replaced that approach.

Normal/control coverage: exact counterexample, mapped precedence (including an
explicit override of fullwidth `T` to `Z`), mapped/unmapped alternation, default
low-byte output, unmapped fullwidth ordinary letters, uppercase `U`, plain input.
Boundary/error coverage: empty input, incomplete `%u006`, invalid-hex `%u00G1`,
plus-to-space, and existing typed map parse/load errors. Existing regressions
retain NUL versus missing-entry distinction and ordinary map isolation.

The targeted baseline regression was run before the fix and failed with literal
`%u2363` instead of `c` (raw output retained). After the fix the locked library
suite passed 295 tests. Exact delivery-head build/test/lint/format evidence is
reported separately in the PR and task checks, not inferred from these precommit
runs.

## Environment, provenance, scope and limits

`environment.txt` records tool versions, inherited Cargo/Rust configuration,
pkg-config and runtime version, archive/library/relevant source hashes.
The Appendix A archive SHA-256 is
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Only the released conversion source was read/compared; no official test corpus
was opened. Installed source was compared byte-for-byte with the archive member.
Only return bytes are compared: no equivalent Rust changed flag exists.
No loading-error message equivalence, rules, logging, captures, collections,
interventions, transaction behavior, other conversions, full suite or random
coverage is claimed. This is author-run ordinary functional QA, not independent
acceptance or complete compatibility proof.

No dependencies, FFI declarations, unsafe code or safety contracts change.
§6.4 affected-object inventory: empty, direct and indirect. This safe branch
only changes the contents of a valid `Vec<u8>` returned as `Cow<[u8]>`. It does
not change pointer validity, lengths as represented by slices, ownership,
lifetimes, concurrency guarantees or any downstream unsafe precondition.
Downstream byte consumers can observe different valid contents; no downstream
safety invariant is changed. No detector or unsafe-path testing is claimed.

## Current-main reconciliation (Merger HOLD #7816608599)

The author imported main `66e0bd29b49ccdf6f1d64056be65e6b2067560b7`
using Swarm `merge_base`; the merge was clean, producing
`95b7b1defddea8ae999ab55c05ede9ac7abeaa2f`. The latest-main tree does
indeed retain literal text for a configured miss, contradicting the fixed tree
and the released conversion behavior documented above. This is the original
unfixed behavior, not an intervening edit that deliberately reversed this fix.
With the imported Git objects, the directional evidence is:

```text
$ git merge-base cb453a594838737ccf7abe8225102ae6283a9178 66e0bd29b49ccdf6f1d64056be65e6b2067560b7
6fb0fd28dc78ca1c6f2b098913a84cd269dc5297
$ git log --oneline 6fb0fd28..66e0bd29 -- crates/modsec/src/transformations.rs
(no output)
$ git diff 6fb0fd28 66e0bd29 -- crates/modsec/src/transformations.rs
(no output)
```

Thus main has neither removed the new regression nor changed this function
since the actual fork. The apparent removal was a comparison of the unfixed
main tree against the unmerged feature tree, not a mainline change. We retain
the generic fallback fix and every regression, including the explained
assertion correction; the installed unmodified native release remains the
behavioral authority. Fresh exact-head checks after importing main are recorded
separately on the PR. This reconciliation does not broaden the compatibility
claim or close the gap, and introduces no new production, dependency or §6.4
impact beyond the already documented empty inventory.
