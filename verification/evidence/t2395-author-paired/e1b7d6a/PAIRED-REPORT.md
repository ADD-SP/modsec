# T-2395 participating Designer paired measurement

Author evidence only; NOT independent review, safety evidence or acceptance.

BEFORE: task workspace.base 6e6375f5c77fc0be2dce8cd05a9a1dd97f987b21.
AFTER: requested production checkpoint 88d23a5134215f288b9c9aa248f8bad2f9872be7.
Both built from clean disposable source checkouts; reference unmodified installed
v3.0.17 public interfaces, pkg-config and runtime versions recorded. No edits,
instrumentation, network, intervention calls or product libmodsecurity dependency.
See REPORT.md for exact ordinary fruit input scope, ordering and limitations.

## Actual result

All 11 configurations accepted on both engines, all 12 transaction ordered
(rule ID, message) observations agree; 60 lifecycle results per engine/endpoint
have the expected Continue/1 encoding. BEFORE returns 11 explicit unsupported
receipts and one byte-equal AZ control. AFTER returns bytes for all transactions,
but only 4/12 full normalized records are equal (empty, absent, neither and
second empty transaction). Eight records with selected nonempty body differ.
This is a confirmed observable framing difference, NOT a compatibility success.
The exact-byte AFTER assertion fails and is retained with traceback and status.

For both-0 native has one LF before C, two LF between C body and E delimiter;
Rust has two LF before C and three LF between C body and E delimiter. Both have
three LF after E body before Z. See after/framing-observations.txt for complete
escaped byte records, lengths and per-transaction findings. Body selection,
canonical C/E order, content, access settings and processed prefixes were
observed as expected, but do not erase the framing mismatch.

## Physical preservation correction

Prior session scratch was reset. The original physical file identity was LOST.
Original source-only artifact 0ba291d4-501f-4531-9ccc-841474010db1 preserves bytes.
This session restored it at /tmp/t2395-author-pair.Jq0wJH and verified ALL original
inputs-sha256.txt entries. Native, BEFORE and AFTER were then rerun using these
SAME restored physical inputs/configurations, without regenerating or changing
them between endpoints. Historical BEFORE remains separately retained; do not
claim inode continuity across sessions. Source-only archives cannot preserve
physical identities on restoration. Raw and normalized sections are retained.
Only native random boundary and wall timestamp are normalized; stable synthetic
transaction IDs and ordering remain intact.

## Reproduction and checks

Restore source-only archive under /tmp/t2395-author-pair.Jq0wJH (mode 700).
Clone /workspace into before-source and after-source, detach at exact SHAs above,
and verify revisions/clean status. run-pair.sh rebuilds both public Rust clients
and native C++ client and runs reference once plus both Rust endpoints on the
same files. Use FRESH before/after output directories and no native-*.log files
before a rerun, since native Serial appends. Historical records must be retained
elsewhere, not appended. Then python3 assert_after.py "$PWD" (currently FAILS).
REPRODUCE.sh is the older BEFORE-only self-contained fresh-root reproduction.
Rust build: stable debug, offline, then --locked; inherited Cargo settings, no
flag overrides. Product lock copied then scratch root added offline; no product
dependency changes. Build steps succeeded separately from assertion failure.
No product tests, Clippy, formatting, coverage or independent review claimed.
Environment data limited to allowlisted version/hash/build settings and paths.

## Proposed §5.5 record for Engineer to retain in Git

Category: semantic difference; status: open; scope: Native Serial selected
nonempty C/E framing. Found at 88d23a5134215f288b9c9aa248f8bad2f9872be7.
Cases: both-0, request-0, response-0, off-0, reqoff-0, rspoff-0, partial-0,
canonical-0. Expected/actual: exact native/Rust bytes in after/ records and
framing-observations.txt; reproduction above. Root cause not asserted here.
No Designer repository edits by assignment; Engineer owns permanent record
and fix. Not independently verified or closed. No broad compatibility claim.
