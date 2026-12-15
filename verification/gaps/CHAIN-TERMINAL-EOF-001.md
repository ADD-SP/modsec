# CHAIN-TERMINAL-EOF-001: terminal unfinished chain behavior

- Category: semantic difference
- Status: fixed locally; independent verification pending
- Scope: a chain starter that is the final compiled rule in one source
- Discovery revision: `72958e4306d16c0083d2fa7dcf335e682a9527d1`
- Evidence: native public API evidence artifact `6c15376b-4ce8-4b28-a3a5-2aac91482526` (`T889-native-public-fruit-chain-evidence.tar.gz`, SHA-256 `b5efeeb1a0d6cf5d4f668e1f36a18a8ce15862fc96dd9370afac011270fe6f02`)

## Counterexample and observation

The paired inputs are `fixtures/ordinary_readback_unfinished.conf` and
`fixtures/ordinary_readback_standalone.conf` in the evidence archive. Each uses
synthetic fruit-labeled GET rules. In v3.0.17, the unfinished terminal starter
loads; its `setvar:tx.fruit=mango` takes effect, demonstrated by a subsequent
phase-2 readback rule retaining `banana-readback` with data `mango`. The
starter's own `mango-terminal` message is not retained. A nonmatching `/pear`
does not trigger readback; a new `/mango` transaction repeats the behavior.
An earlier ordinary phase-1 apple rule remains observable. Removing that
ordinary rule does not change the setvar/readback result. Standalone and
completed matching controls retain their own terminal message; a completed
nonmatching child suppresses it while readback remains. Missing-ID standalone
and unfinished-chain controls both reject with “Rules must have an ID”.
Marker, comment, and final-newline variants preserve observed effects.

Reproduce the native run by restoring the artifact under `/tmp/fruit-chain`,
then running `./run.sh` and `python3 summarize.py` from that directory. Source
and environment provenance and exact raw output are included. This is a
single-source EOF observation only; it makes no claim about continuation
across separately loaded sources, duplicate IDs, or defaults inheritance.

## Fix and regression

At compilation, a chain starter with no following continuation is treated as
an ordinary executable rule only when it is the final rule in that compiled
source. Its actions remain executable; its chain-level log/message metadata is
suppressed, matching native retained effects. A missing continuation before a
later rule remains an error. Normal chain lowering and validation (including
required IDs) are unchanged. Regression tests are in
`crates/modsec/tests/terminal_unfinished_chain.rs`.

Independent v3.0.17 comparison of the Rust implementation and new revision
remains outstanding.
