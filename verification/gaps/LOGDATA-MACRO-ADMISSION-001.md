# LOGDATA-MACRO-ADMISSION-001

**Category/status:** semantic difference; implementation candidate, independent recheck pending.  
**Scope:** ordinary `logdata` macro-family admission, including `SecAction` and `SecRule`; not message macro admission, action-update syntax, or assignment execution.  
**Origin:** public Engine #861 report #7763626778, native v3.0.17 comparison; implementation baseline `f24ff26208b1861fdd9dc94274d4beec6be1b164`.

The native loader rejects retained `GROVE:rind` and `REQUEST_BASENMAE` references before transactions, including in an ordinary `SecRule` that misses its condition. Rust previously accepted these rules and could report `InvalidMacro` at runtime. Empty `RULE:`/`RULE.` members are the related malformed-reference regression; bare `RULE` and nonempty unknown `RULE` members remain valid.

The implementation now checks `logdata` macro families during compile, preserving recognized built-in families and registered extension names. It does not claim registered extension providers can be evaluated in retained text: the existing runtime expansion path receives no variable registry. `msg` semantics remain unchanged; unrelated targets and action-update syntax are unchanged. Existing errors for keyed scalar `DURATION` and count selectors remain covered.

## Reproduction and evidence

Native paired measurements were recorded by participating design agent in artifact `3402e0cf-4082-4163-bf0f-e0565452f860` (SHA-256 `68046aefebda4f1466fa2f9d49fb8787ce5266141016f02b3e51c566c8e6805a`). The archive contains the source/fixtures, commands, allowlisted environment/build provenance, and native raw output; it is design evidence, not independent verification. Its local reproduce script is `/tmp/t1695-families/reproduce.sh` when the artifact is restored. Native v3.0.17 rejected both wrong references in both action and rule retained text at line 3 with “Expecting a variable”, before any transaction. Controls accepted `RULE`, `RULE:rind`, `RULE.rind`, `RULE.id`, `REQUEST_BASENAME`, and missing `TX.rind`; rule/transaction observations and limitations are in the artifact.

Author regression: `cargo test -p modsec --test duration_text_admission --locked`. Paired Rust-before/after execution on identical physical fixtures, full ordered transaction readbacks, and independent verification remain outstanding. No claim of complete compatibility is made.
