# Ordinary log phase-default native replay evidence

This directory contains all 40 physical synthetic configuration files, the native client source, its two benign synthetic inputs, per-file SHA-256 manifest, raw native output, and normalized observations. The files are public so another reviewer can repeat the exact replay; they are not the unavailable historical #916 archive. No real rules, live traffic, instrumentation, or product FFI are involved.

## Reproduction

From this directory, with the official unmodified installed ModSecurity 3.0.17 development library/client:

```sh
sha256sum -c fixtures.sha256
c++ -std=c++17 -Wall -Wextra -Werror client.cpp $(pkg-config --cflags --libs modsecurity) -o native
./native fixtures/*.conf >raw.tsv 2>run.stderr
python3 normalize.py
```

The author's fresh replay verified all 40 hashes and succeeded. The installed client reported ModSecurity v3.0.17. `raw.tsv`, `normalized.json`, and `summary.tsv` preserve exact observations. `inputs.tsv` defines synthetic requests. `commands.sh` records the same commands; `build.stdout`/`build.stderr` and `run.stderr` are from this replay.

## Bounded findings

The observed results distinguish retained rule labels from TX `setvar` effects: TX changes occur even when inherited `nolog` suppresses the retained labels. Explicit rule-level `log`/`nolog`, effective phase defaults, declaration order, chains and lowercase/mixed-case spellings are represented by named fixtures. This is a bounded behavior observation, not a claim of complete compatibility. It does not measure audit sink output or other rule semantics. The Rust-side replay is documented in the PR and remains distinct from this native run.

## Late phase-1 nolog control

The Rust regression `late_phase_one_nolog_default_suppresses_explicit_phase_one_but_not_explicit_log` and native replay use the same physical source, `fixtures/late-phase1-nolog-explicit.conf`. Verify its paired evidence with:

```sh
sha256sum -c late-phase1-nolog-explicit.sha256
c++ -std=c++17 -Wall -Wextra -Werror client.cpp $(pkg-config --cflags --libs modsecurity) -o native
./native fixtures/late-phase1-nolog-explicit.conf
```

The native client reports v3.0.17, loads the file, and retains only rule `188723` (explicit rule-level `log`) at request headers; implicit `188721` and explicit phase-1 `188722` are suppressed by the late phase-1 `nolog` default. The three identical requests (PUT, PATCH, PUT) show the same retained-label behavior. The exact captured native output is `late-phase1-nolog-explicit.raw.tsv`; the sidecar hash manifest covers source and output. This fixture makes no claim about audit sink output.
