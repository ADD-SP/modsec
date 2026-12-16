# T-1709 continued physical EOF reproduction

This is a small, independent, benign local reproduction of the file/memory physical-continuation discrepancy reported in public PR #868 comment 7764488520. It reconstructs the publicly shown `quince-8!#2` case and the public report’s described label matrix, and adds a comma-label regression; it is not the private original 43-file corpus, nor a claim to reproduce all byte-exact source inputs of that report.

## Inputs and observations

`fixtures/` contains 24 paired matrix rules plus one exact public minimal input (`public-minimal.conf`); the separate minimal input has no final newline: four ordinary labels (`quince-8!#2`, `pomelo.note_6!`, `rambutan`, `guava,durian`). The first three reconstruct the public 18-case matrix dimensions; the comma case adds six permanent comma-label boundary regressions, LF/CRLF interior prefix, and physical suffix EOF/LF/CRLF. `fixture-hashes.txt` hashes the exact checked-in bytes. The native driver runs each exact fixture by memory and file loading, then fresh PATCH / GET / PATCH transactions. It checks load success, ordered rule IDs/messages, retained message bytes and data (hex in stdout), and empty logdata. A preceding `setvar:tx.fruit=pear` and following `TX:fruit @streq pear` rule verify readback/action order. PATCH delivers IDs `[87501,87502,87503,87421]`; GET delivers `[87502]`; fresh PATCH repeats the first sequence. `native.stdout` retains all 50 groups; `native.stderr` retains native logger output (the connector callback is intentionally not installed). The native command reported `groups=50 failures=0`.

Rust paired test: `crates/modsec/tests/final_unterminated_continued_action.rs::continued_terminal_messages_match_for_file_and_memory_eof_endings` uses the same 24 fixture dimensions and has a separate exact public-minimal regression through both loading paths; it asserts retained messages, nonmatching methods, and fresh transactions. `rust-prior.log` is the expected failure on actual pre-fix checkout `2ffe881383ac63e88028a931505c3ae095dae9bf`, using `/tmp/t1709-prior-target`; it fails on the first file case with `line 5: invalid action list`. `rust-prior-minimal.log` records the exact public minimal input failing at `line 2: invalid action list` on the pre-fix revision. `rust-corrected.log` is the corrected checkpoint test run (`CARGO_TARGET_DIR=/tmp/t1709-corrected-target`): 11 passed, no ignored/filtered tests. Existing controls in that target retain unknown-action and following-declaration rejection, historical pear/citrus cases, and included-file behavior. A separate include EOF test checks continued rule acceptance and typed/path-associated unknown-action rejection.

## Reproduction commands

From repository root, with the supplied local ModSecurity v3.0.17 installation:

```sh
pkg-config --modversion modsecurity
c++ -std=c++17 -Wall -Wextra -Werror verification/gaps/evidence/T-1709/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/t1709-native
/tmp/t1709-native > /tmp/t1709-native.stdout 2> /tmp/t1709-native.stderr
cargo test -p modsec --test final_unterminated_continued_action --locked
```

The native driver regenerates the same fixtures under `fixtures/`; `validate_fixtures.py` verifies the matrix and public-minimal source bytes, and compare hashes with `sha256sum -c verification/gaps/evidence/T-1709/fixture-hashes.txt`. Native `pkg-config --modversion modsecurity` returned `3.0.17`. Only local synthetic rules and loopback transaction metadata are used. No external target, traffic, security configuration, instrumentation, or private artifacts were used.

This reproduction verifies the reported root within the stated bounded cases. It does not cover arbitrary syntax, the native original full corpus, all 18 exact variants from the independent report, or independent review. See the public report and limits in the bilingual `FINAL-ACTION-DELIMITER-001` gap record.
