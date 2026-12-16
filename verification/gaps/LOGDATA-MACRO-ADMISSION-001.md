# LOGDATA-MACRO-ADMISSION-001

**Category/status:** semantic difference; implementation candidate, independent recheck pending.  
**Scope:** ordinary `logdata` macro-family admission, including `SecAction` and `SecRule`; not message macro admission, action-update syntax, or assignment execution.  
**Origin:** public Engine #861 report #7763626778, native v3.0.17 comparison; implementation baseline `f24ff26208b1861fdd9dc94274d4beec6be1b164`.

The native loader rejects retained `GROVE:rind` and `REQUEST_BASENMAE` references before transactions, including in an ordinary `SecRule` that misses its condition. Rust previously accepted these rules and could report `InvalidMacro` at runtime. Empty `RULE:`/`RULE.` members are the related malformed-reference regression; bare `RULE` and nonempty unknown `RULE` members remain valid.

The implementation now checks `logdata` macro families during compile, preserving recognized built-in families and registered extension names. It does not claim registered extension providers can be evaluated in retained text: the existing runtime expansion path receives no variable registry. `msg` semantics remain unchanged; unrelated targets and action-update syntax are unchanged. Existing errors for keyed scalar `DURATION` and count selectors remain covered.

## Reproduction and evidence

Native paired measurements were recorded by participating design agent in artifact `3402e0cf-4082-4163-bf0f-e0565452f860` (SHA-256 `68046aefebda4f1466fa2f9d49fb8787ce5266141016f02b3e51c566c8e6805a`). A second paired author-side artifact, `056d4e28-cd66-4c3b-8b65-20b49863b4cc` (SHA-256 `1e98cd8d024d711afa937a24d65e12218fd0c72def39788d38842402b02629ae`), covers 24 shared physical fixtures against native v3.0.17 and Rust before/after, separate locked target directories, ordered readbacks, commands, source/provenance, and raw plus normalized results. These are participating-author evidence, not independent verification. Native rejected wrong references at load time for both SecAction and ordinary SecRule, while the Rust baseline accepted them; the changed Rust revision rejected them at load. Native also rejected empty `RULE:`/`RULE.` members at line 4 (the original 18-file fixtures reject at line 4, not line 3); nonempty and bare controls and missing `TX` were accepted. The paired run also recorded never-hit wrong references and before-error effects. Exact fixtures, raw observations, `bash reproduce-pair.sh /workspace`, environment allowlist, and limitations are in the artifact.

Author regression: `cargo test -p modsec --test duration_text_admission --locked` (6 passed). Paired Rust-before/after execution is complete as author-side evidence; independent verification remains outstanding. The implementation's typed syntax errors provide line/path where available, but this evidence does not establish precise byte or diagnostic source ranges. No claim of complete compatibility is made.
