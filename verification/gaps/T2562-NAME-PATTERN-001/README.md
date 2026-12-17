# T2562-NAME-PATTERN-001 — combined and form argument-name selection

Status: scoped fix implemented; independent verification pending. Discovery SHA:
`edc150fff08b023144f65b0ad53e58c794a5eb8b`. Public scope: #1154,
comment #7820706153. Category: missing selection semantics, not new syntax.

This record extends the GET-name scope in `T2255-NAMES-PATTERN-001.md` to
`ARGS_NAMES` and `ARGS_POST_NAMES`; it does not replace or close that record.
The original fresh before streams remain in `before/`. Rules and clients in
this directory use only new isolated garden pass/log inputs, not prior suites.

## Observation and correction

The baseline loads `garden.conf`, but slash/prefix name selection yields no
combined/form pattern events (bare and literal controls still work). Numeric
pattern counts are zero. Native 3.0.17 selects physical names, case-insensitively
by default, honors `(?-i)`, retains duplicate counts, and exposes the final
matching first-seen name group in the singular message context.

The fix enables the existing compiled matcher for these two families, includes
them in existing numeric pattern count resolution, and derives singular context
using the existing A2 shared grouping helper. It does not change that helper,
physical host readback, GET effect order, parser, dependencies, TX effects,
MULTIPART_NAME, or headers. The smallest distinguishing input is one query
`/garden?garden_pear=1` with `ARGS_NAMES:/^garden_/ @unconditionalMatch` (or one
form `garden_rose=4` with `ARGS_POST_NAMES:/^garden_/`), phase 2, pass/log.
The full retained matrix also checks literal/bare controls and ordered logs.

Fresh author comparison: six ordered event streams agree (query, enabled
URL-encoded, text-only multipart, reverse order, shared cross-source grouping,
and absent names). Each includes a second empty isolated transaction using the
same ruleset. Raw outputs are `native-*.txt` and `rust-*.txt`; event normalization
only removes non-event version/load/stage lines and never sorts events. Each
entry retains rule ID and message. Native public stage return values are also
retained. Rust stages return success and pass-only outcomes. Readback tests
preserve physical POST name order, literal ASCII-case-insensitive filtering,
and the deliberate literal-only host readback contract (not native API parity).

## Open limits / syntax distinction

Malformed `:/[/` is **accepted** by native 3.0.17 but rejected at Rust load time;
both raw outcomes and inputs are retained as `invalid-*`. This separate syntax
acceptance gap is explicitly open, not a failed name selection, and is not
rewritten here. The permanent Rust error-path test records current behavior,
not an assertion of native compatibility. No general PCRE, unions, exclusions,
chains, multiMatch, captures, TX replay, file parts, JSON/XML, or other family
compatibility is claimed. Existing GET/TX gaps remain open. Independent
exact-head review and §6.4 assessment remain required before merge/closure.

## Reproduction and provenance

```sh
c++ -std=c++17 verification/gaps/T2562-NAME-PATTERN-001/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2562-native
cargo build --locked -p modsec --example t2562_pair
python3 verification/gaps/T2562-NAME-PATTERN-001/run.py
cargo test --locked -p modsec --test request_count name_patterns
```

Installed reference: pkg-config `3.0.17`; runtime `ModSecurity v3.0.17 (Linux)`.
Reference archive SHA-256:
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Unmodified installed library, public API only, no instrumentation or traffic.
Rust `1.100.1 (20ddd0171 2026-11-25)`, Cargo `1.100.1`, rustfmt
`1.12.0-nightly (cb1dc3302d 2026-12-11)`. Inherited build flags and unchanged
Cargo.lock. Before built from the discovery SHA with the same fresh public
client. AFTER is bound to the accompanying implementation commit; exact-head
build/test/Clippy/format ledger is published separately on the PR. The first
six targeted tests passed before the seventh grouping regression was added;
final complete execution is required. No independent or exhaustive claim.

§6.4: no unsafe/FFI source edits. These newly enabled patterns indirectly use
existing `crate::regex::Regex::{new,is_match}`, implemented solely through the
safe third-party `pcre2` crate API (`regex.rs:44–65`). No project-authored unsafe
object is identified as affected. Driver was alerted before this narrower source
assessment; the assigned second reviewer must confirm the indirect scope.
Ordinary checks are not substitutes if an affected §6.4 object is identified.

## Integrated follow-up

See [integration/README.md](integration/README.md) for the actual main merge,
new header/terminal-query/multipart interaction controls, and the discovered
standalone name-pattern capture/context mismatch and bounded fix. Earlier
no-capture claims describe the initial delivery only; this follow-up covers
standalone combined/form name-pattern captures. Other open limits remain.
