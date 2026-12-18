# FILES-FILENAME-STAR-001 — Extended filename precedence

- **Category/status:** missing parser capability; open, independent verification pending.
- **Found on:** `7d6a600250497289671bb560874c830789ce7d1f` during T-2659;
  persists at `46fa4ac80d04c91e594896e972b49c483ea54c70`.
- **Scope:** ordinary inert multipart field `fruit` with
  `filename="first.txt"; filename*=UTF-8''star.txt`, body `plum`.
- **Inputs/evidence:** `verification/files-host-metadata/filename-star.body`,
  `probe.rules`, `native.cpp`, `native.stdout`, `rust-before.stdout`,
  `rust-after.stdout`; exact commands in `run.sh` and `README.md`.
- **Native:** unmodified public v3.0.17 selects `star.txt` at phases 2 and 3;
  keyed `FILES:fruit @streq star.txt` matches (IDs 243/343).
- **Rust:** selects `first.txt`, matching IDs 240/340 instead.
- **Root cause:** the minimal multipart parser extracts only the ordinary
  `filename` parameter; extended parameter parsing/decoding is not implemented.
- **Disposition:** independent of host-label merge/publication. Preserved as an
  explicit failing comparison control in T-2659, not counted as compatible.
  No fix or full extended-parameter grammar claim. Gap remains open.
