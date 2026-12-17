# FRUIT-HEX-PAIR-001: unsigned digit addition

- Category/status: semantic difference; fixed by this task, independent verification pending. Keep open until independent verification passes.
- Discovery revision: `0b3f086930d544821b1391e8b4a2c5b409ed50e8`, after #1181. Scope: ordinary synthetic fruit labels through `t:hexDecode`, separate from the original UNIT vector and from harness factory changes. No official test inputs were executed here.
- Raw input/minimal counterexample: header `X-Fruit: apple` in `native.cpp`; the mismatching pair is `pl` inside that label. Native logdata after `hexDecode,hexEncode` is `b9a5`; pre-fix Rust is `b995`. `plum` also distinguishes addition (`a5f6`) from OR (`95f6`). `pear` and `guava` are controls where OR happens to agree. Uppercase variants, encoded apple, odd-length encoded apple, empty and single-character labels, and the retained `4x` control are included. All 14 inputs and both full rule texts are permanently preserved in the probe and integration test.
- Root cause/design: #1181 corrected digit mapping, but `hex_decode` still OR-ed its two mapped values as though each were restricted to four bits. v3.0.17 `x2c` multiplies an unsigned byte by 16, narrows to unsigned byte, then adds the second mapped unsigned byte and narrows again. Use explicit wrapping multiply/add; no input recognition, shared digit-map change, or changes to other transformations.

## Defined-behavior boundary

Released `src/utils/string.h:214–231` declares `digit` as `unsigned char`, **not signed char or int**. Digit mapping uses promoted integer subtraction/addition followed by unsigned-byte conversion. For ASCII letters the mapped values are 10–35. Multiplication is at most 255 * 16 = 4080 and addition at most 255 + 255 = 510, both representable as `int`; narrowing is defined modulo 256. There is no signed left shift in `x2c`. Thus disputed plain letters have defined byte results. We did not run a diagnostic UB probe or instrument official code. `hex_decode.cc` guards empty strings, reads only complete pairs, writes behind the read cursor and terminates within the original nonempty string, then resizes. The synthetic public-header examples remain within this ordinary path. No claim about all native code or unrelated inputs follows.

## Reproduction and evidence

Run from repository root, in the supplied offline image:

```sh
c++ -std=c++17 verification/gaps/T-2476-fruit-hex/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2476-native
/tmp/t2476-native > /tmp/native.tsv 2> /tmp/native.stderr
cargo test -p modsec --test label_semantics hex_decode_fruit_pairs_add_digits_before_byte_truncation --locked -- --nocapture
```

`native.tsv` and `native.stderr` preserve raw public-API observations and original logs; `rust-before.txt` preserves the failing test at the discovery source revision with the new regression, `rust-after.txt` the corrected run. Native rules load 1 rule; each preparation and phase return is 1, each transaction logs exactly one message with ID 247601/message `fruit pair` and the indicated data. Rust loads successfully, returns `Continue` and asserts identical message count/ID/text/data. Native integer returns and Rust `Continue` are reported separately, not equated numerically. No disruptive action is configured. The only byte projection is explicit `hexEncode` in the same rule on both sides; this preserves every transformed byte. Native raw logs contain nondeterministic transaction IDs/times; these are retained but not compared. This evidence compares the applicable header-phase outcomes and message associations, not audit files, later phases, captures or persistent collections.

`versions.txt` records tool/runtime versions, source archive and relevant source hashes and inherited flags. Installed unmodified `/usr/local` 3.0.17 is reused through its public APIs; it is not rebuilt or instrumented. No dependency or FFI/unsafe code changes. Direct/indirect project-owned unsafe objects affected by this arithmetic-only change: none identified; this safe transformation feeds the existing safe API and is not used as a memory-safety invariant. No Safety substitution is claimed. This is narrow author evidence, not independent verification or all-byte compatibility proof.

Validation commands/results at exact checkpoint are reported separately in the PR and task ledger. English technical record; [Chinese summary](README.zh-CN.md).
