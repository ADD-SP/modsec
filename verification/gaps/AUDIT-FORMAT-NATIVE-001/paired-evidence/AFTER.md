# T-2125 paired author evidence: combined BEFORE and AFTER

Participating Designer evidence, NOT independent verification or a product-test run.
BEFORE actual task fork: 566fdab901746cb2ff8de91ad4d753f0191ac9a6.
AFTER requested exact production checkpoint: 9e5d7a68381c0e5d5e9a9daa947c7ef05899b64d.
Actual disposable /tmp/t2125-after HEAD was asserted equal to the requested SHA.
No product edits or commits. Scratch example only; source-built C++ and Rust clients.

## Preservation limitation

The prior turn's /tmp/t2125-evidence was absent in this resumed workspace.
Restored its source-only BEFORE artifact a0b1328d-41b5-4b4d-aea0-6031500be962
(SHA256 c62359908803619cbc37d55a0e5a95e8968577615076248817ff07c5137a746b)
to the same absolute paths. All 23 rule files and inputs.tsv pass the preserved
SHA256 manifest. Both AFTER clients read the SAME restored physical files;
BEFORE-to-AFTER byte continuity is verified, original inode continuity is NOT.
BEFORE raw results remain unmodified. No regenerated or similar rules substituted.

## Actual observations, separate from assertions

23 rule files / 46 fresh AFTER engine executions, all process exits zero.
C++ compilation C++17 -Wall -Wextra -Werror passed; Rust --locked public-client
build passed. Installed reference pkg-config and runtime both v3.0.17, linked
/usr/local/lib/libmodsecurity.so.3. No reference modifications/instrumentation.
Environment allowlist is in after/environment.txt. No process environment dump.

* Explicit Native, native, NATIVE, nAtIvE, duplicate Native now accept in Rust,
  unlike BEFORE. For each, both engines emit two actual A/Z records with equal
  declared-normalized physical content and ordered message IDs.
* Omitted format remains accepted with the same two-record agreement.
* Off explicit/omitted Native: zero records, ordered positive messages preserved.
  RelevantOnly explicit/omitted: one positive record, no negative record.
  Rule-engine Off/RelevantOnly explicit/omitted: zero records/messages.
  All these agree in normalized records and message order.
* Lowercase directive `secauditlogformat Native` STILL differs: reference accepts,
  emits two Native records; Rust rejects line 4 unsupported directive syntax.
  Exact shared fixture and raw rejection are in after/directive-lower.
* Missing, Fruit, quoted Native, unclosed quote, extra argument, Native then Fruit:
  both reject; retained diagnostic strings are not required to match verbatim.
* JSON/json and Native then JSON: reference accepts and writes two JSON records;
  Rust rejects. JSON then Native: reference accepts and writes two Native records;
  Rust rejects the earlier unsupported JSON. These are observed unsupported
  format/admission controls, not Native fallback parity or a request to implement
  other formats. No JSON normalization parity is asserted.

The original AFTER assertion program FAILS with exit 1 at directive-lower.
Full traceback and exit status are retained. This is not a client execution or
build failure; it is an actual scoped assertion failure. Other claimed agreements
are directly visible per row in after/comparison.json, not inferred from exit 0.
combined-comparison.json joins actual acceptance and effective output observations.
No assertion was weakened to hide the lowercase-directive counterexample.

Normalization remains exactly the BEFORE function: replace A/Z boundary token
content and timestamp/offset content only; retain delimiters, bracket structure,
identities, connection fields, newlines, record order. Rust uses explicit synthetic
context; native uses its own clock/token. This does not prove raw clock parity.
Native's real local sink bytes are captured; Rust returns explicit serialization
and creates no automatic sink. No general sink-delivery parity is claimed.

Public #1032 comment 7793323449 full body is preserved. These reconstruct its
new apricot/mulberry OPTIONS, supplied E/F identities, phase-1/5 pass/log facts,
Serial A/Z and explicit Native loading counterexample; the public source did not
supply the original fixture bytes. Method/URI nolog predicates remain present,
but their matching is not inferred from retained messages. One phase-5 call per
transaction here, no repeat-logging or automatic-identity claim.

## Reproduce

Restore this directory at /tmp/t2125-evidence in the reference image, create a
clean disposable clone at the fixed revision (do not run in product checkout):

```
bash /tmp/t2125-evidence/run.sh after /tmp/t2125-after 9e5d7a68381c0e5d5e9a9daa947c7ef05899b64d
python3 /tmp/t2125-evidence/assertions.py after
```

The latter is expected to fail at directive-lower on this revision. BEFORE uses
its fixed SHA and the same run.sh, per REPORT.md. Running overwrites that stage's
observations; preserve the bundle before reproducing. Client source and scripts,
raw observations and normalized strings are included; binaries/target excluded.
Only local finite benign fruit pass/log synthetic audit files were used. No
traffic, intervention API, security testing, corpus, suite, credentials, real
policy or instrumentation. No product tests, Clippy, format, Miri, coverage,
performance, dependency admission or full message-metadata parity claimed.
