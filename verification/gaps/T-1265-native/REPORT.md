# T-1265 native retained-tag measurement (participating design input only)

Measurement performed 2026-12-15, scratch only; no repository edits, Rust execution,
review approval, or independent compatibility verification. Input selection was
the test phase_one_tag_bytes_preserve_order_duplicates_empty_and_encoding_per_occurrence
in #694 commit 86e1c9cb7ad4cca33e367737c70f6efc1f7839db.
The physical rules.conf is the exact four-line configuration from that test.
inputs.tsv supplies the two original byte sequences, repeats both in new transactions,
adds an explicitly present empty X-Missing header, and ends with a fresh GET nonmatch.
Share these exact physical files with Rust pairing, not reconstructed approximations.

## Actual native observations
New C++ client compiled successfully with -Wall -Wextra -Werror; run exit 0.
Native runtime and pkg-config both identify v3.0.17. loadFromUri returned 3
(three rules), with empty parser errors. processURI and processRequestHeaders
returned 1 for all six transactions. Header calls returned 1 where invoked;
the client's -1 values mean "not called", not a native error.

Every matching POST retains exactly three messages, IDs 99011/99012/99013 in order.
- Occurrence 0 has four ordered tags: fruit:<original bytes>, duplicate,
  duplicate, and a zero-length string.
- Latin-1 fruit header 70ea636865 yields tag 66727569743a70ea636865.
- UTF-8 fruit header 70c3aa636865 yields tag 66727569743a70c3aa636865.
- Occurrence 1 has exactly one zero-length tag.
- Occurrence 2 has no tags (list length zero), distinct from one empty tag.
- Repeated alternating encodings produce their respective original bytes again.
- Absent X-Missing and explicitly present empty X-Missing yield the same empty
  expanded tag; absence is not turned into a missing tag occurrence.
- Final fresh GET yields zero retained messages; no prior tag occurrence leaks.
- Messages remain fruit tags / empty tag / no tags; m_data is empty for all.
  raw.stdout records exact m_message, m_data and each m_tags value as hex.

## Reproduction
See commands.txt. Extract this bundle, compile the enclosed client.cpp freshly,
then run from its directory with config ./rules.conf and input ./inputs.tsv.
No archived script or binary was executed in this measurement. No binary is bundled.
The public API is unchanged: transaction.m_rulesMessages, RuleMessage.m_rule.m_ruleId,
m_message, m_data, and m_tags. processURI argument order is URI, method, version.
No callbacks are installed; default warning output is preserved verbatim in raw.stderr.
No normalization was applied to raw outputs. Runtime-generated IDs appear only in
stderr and are not used to compare tag bytes.

## Environment, source, license/advisory checks
environment.txt records compiler, loader dependencies, library SHA-256, runtime and
pkg-config identity, reference tarball SHA-256, native CHANGES advisory references,
Apache-2.0 LICENSE heading and SECURITY.md policy. features.txt records build options.
Reference tarball hash is the mandated
f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50.
source-check.txt compares archived C/C++ and parser sources/headers with the local
source tree; no source changes or instrumentation were made.
Published advisory checks here are limited to the shipped upstream CHANGES references
(including CVE-2026-52761, CVE-2026-52747, CVE-2026-42268, CVE-2026-30923,
CVE-2025-27110) and upstream security policy. This is not a current comprehensive
advisory database assessment. No new dependency or production library was added.

## Boundaries
Native measurement only, using synthetic offline labels. No network traffic,
security testing, offensive activity or live interactions. No finalized audit,
later phases, callbacks, disruptive actions, or broader msg/logdata coverage tested.
No unsupported raw-value fallback or conversion was used: std::string bytes were
read directly from retained public objects. Absence of counterexamples within these
six rows is not a general compatibility claim. Rust pairing remains author's work.
Build scope: fresh scratch C++ client only, pass. Native run scope: six rows, pass.
Rust build/tests/Clippy/format: not executed (outside assignment). Keep those steps
separate in downstream evidence and reuse valid unaffected results.
