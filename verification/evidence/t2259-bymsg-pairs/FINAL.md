# T-2259 requested endpoint f87df2c: participating author evidence

Measured by agent-5339, participating Designer, NOT independent verification.

## Endpoints and result

Original actual task workspace.base BEFORE: d51f6b1e69ef31fa880991cc476f0ba2b0d32a51.
New requested AFTER: f87df2c004d7c5b1f97769a2f47c461b71a9417e.
Exact endpoint is recorded in raw/final/endpoint.txt. A clean detached disposable
source checkout was used; only the temporary public Rust consumer was added there.
Primary production workspace was not edited. Neither archived executable nor
instrumentation was used. Existing BEFORE and intermediate records are preserved.

24 configurations: native accepts18, Rust accepts19. 13 original BEFORE loading
differences are repaired. But all three differences recorded in AFTER.md at
3e2961f remain at f87df2c: upper-single load false acceptance; key-case-miss and
collection-lower public matched-name spelling differences. Raw and normalized
records match the intermediate measurements exactly. 540 common-accept phase
snapshots:510 agree,30 differ. Expected native assertions pass; Rust assertions
fail for the two spelling configurations. The single-quote configuration is a
load-acceptance mismatch, irrespective of successful Rust transactions.

This endpoint does NOT contain the fixes announced by the author. No result is
claimed for a future production checkpoint. A concrete new exact-SHA request is
needed for another AFTER run. See AFTER.md for detailed discriminating witnesses
and BEFORE.md for initial controls, setup, normalization and limitations.

## Checks and reproduction

Fresh locked Rust public consumer build with RUSTFLAGS=-D warnings passed.
Fresh g++17 -Wall -Wextra -Werror pkg-config consumer build passed.
Both read each identical physical .conf and .tsv in evidence/fixtures. Installed
unmodified public ModSecurity3.0.17 was reused, not rebuilt or independently
byte-certified. Version/runtime records and allowlisted build settings are retained.
No product tests, Clippy, formatting, coverage or Safety claim is made here.

Extract source-only archive, do not regenerate inputs:

```sh
cd evidence
sha256sum -c inputs.sha256
git -C /path/to/repository worktree add --detach /tmp/t2259-final f87df2c004d7c5b1f97769a2f47c461b71a9417e
bash run.sh /tmp/t2259-final reproduced-final /tmp/t2259-bins
python3 compare.py reproduced-final
```

Actual commands were the same with label `final` and binary directory
/tmp/t2259-pairs/bin. compare.py emits separate assertion and behavior results;
its exit0 does NOT mean compatibility. See summary-final.json.

Public #1078 discussion was reread completely (five items, terminal page) through
read_discussion; comment7800172837 matches preserved full body ignoring final
newline. Exact public apache fence SHA256 remains
2dbfecec4e7b1ec584c8eb7220a2452d178bc6c0df3ac6c5638b9307108e2b4f.
Public inline directives and disclosed inputs were preserved. The public comment
never specified full historical file bytes; reconstructed unspecified facts and
missing historical identities remain disclosed in public-extraction.json.

## Continuity and scope

Another host reset removed /tmp/t2259-pairs. Restored exact combined artifact
d808d34a-c3e9-43a2-8baf-833dbb778523 (archive SHA256
a776b8120dd3fd5654ba9f6f0b7beed41c648d33678ab7e30941f32fcfb64e75).
All input hashes verified unchanged; no input generation occurred. Both clients
read shared restored files; cross-turn same-inode continuity is unavailable.
physical-final.txt records current identities. Original BEFORE/AFTER identities
remain preserved. Scope is finite ordinary synthetic fruit pass/log transactions,
public APIs only, no traffic, policies, interventions, safety or security testing.
