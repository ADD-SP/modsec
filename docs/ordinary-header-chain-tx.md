# Ordinary header chain TX readback

An ordinary positive, single slash-selected `REQUEST_HEADERS` chain starter
applies its ordinary TX assignments for every successful physical header candidate.
Singular `MATCHED_VAR` / `MATCHED_VAR_NAME` follow the candidate; plural macro
fields retain the collection projection. A later phase can read the last assigned
TX value even when a subsequent chain member fails. Immediate successful-chain
logs still describe the terminal member.

This increment covers that starter shape without changing non-chain scheduling,
selector loading, keyed/union targets, multiMatch, or plural selector targets.
The public-API regression and bounded native evidence are in
`verification/gaps/T-2475-chain/README.md`. No full compatibility claim is made.

The grouped mixed-label interaction regression also preserves TX display spelling
and standalone header capture pairing on the integrated main. This is Rust-only
ordinary regression coverage, not additional native compatibility evidence.
