# T-2259 paired author evidence: requested corrected endpoint

Measured by agent-5339, participating Designer, NOT independent verification.
This report supersedes FINAL.md for latest endpoint results; older records are
retained with their actual endpoint provenance, not relabelled.

## Endpoints and actual findings

BEFORE is actual task workspace.base d51f6b1e69ef31fa880991cc476f0ba2b0d32a51.
Requested AFTER is 29825c49d6a0925709d65bdff06089d6f0621d3d, verified from
clean disposable checkout and retained in raw/corrected/endpoint.txt. Primary
production files were not touched. No implementation, instrumentation, Safety,
security, interventions, traffic, corpus or policy testing was performed.

24 preserved finite ordinary synthetic fruit pass/log configurations:
* BEFORE native accepts18, Rust5:13 loading differences.
* AFTER native18, Rust18: zero loading differences.
* Previous upper-single false acceptance is fixed (both reject).
* Previous key-case-miss matched-name spelling difference is fixed.
* ONE observable residual remains: collection-lower. Native emits
  `1|ARGS_GET:tray|empty/ARGS_GET:tray`, Rust emits
  `1|args_get:tray|empty/args_get:tray` in rule83502 message logdata.
  The same difference is visible in later header/body witness messages.
  The shared physical fixture uses
  `SecRuleUpdateTargetByMsg BeRrY args_get:tray` with ordinary query fruit
  values; see fixtures/collection-lower.conf and .tsv for complete inputs.
* 540 common-accept transaction/phase snapshots:525 equal,15 different.
  Native expected assertions all pass; Rust collection-lower expected message
  assertion fails. Other expected message and public phase-return assertions pass.
  Acceptance, actual observed behavior, and assertions are separate quantities.

Raw ordered public records are in raw/corrected; normalized records and exact
assertion results are comparison-corrected.json and summary-corrected.json.
No logdata case normalization was applied: these bytes are host-visible and
persist through ordinary TX reads. Return conventions differ by public API;
assertions check native1 and Rust Ok(Continue) separately. Both clients read the
same physical rule and transaction paths, without copying engine-specific inputs.

## Build and reproduction

Fresh locked Rust public consumer build passed with RUSTFLAGS=-D warnings.
Fresh C++17 -Wall -Wextra -Werror pkg-config public consumer build passed.
Build outputs retained separately. No product test, Clippy, formatting or coverage
claims. Both clients were compiled from preserved sources, not archived binaries.
Installed unmodified public ModSecurity3.0.17 is used; no library rebuild or
independent installed-library byte certification is claimed. Allowlisted compiler,
platform and pkg-config versions/flags are in versions-corrected.txt; native
runtime version appears in raw outputs. No full environment was collected.

```sh
cd evidence
sha256sum -c inputs.sha256
git -C /path/to/repository worktree add --detach /tmp/t2259-corrected 29825c49d6a0925709d65bdff06089d6f0621d3d
bash run.sh /tmp/t2259-corrected reproduced-corrected /tmp/t2259-bins
python3 compare.py reproduced-corrected
```

Actual commands used label corrected and /tmp/t2259-pairs/bin. The compare.py
exit0 is successful report generation, NOT assertion or compatibility success.

## Public examples and continuity

Read all five #1078 discussion items through terminal page again. Full public
comment7800172837 body matches preserved text ignoring trailing newline; exact
fenced rule hash remains recorded in public-fence.sha256. Public examples and
inputs remain unchanged, with unspecified historical facts and unavailable
historical full file bytes disclosed in public-extraction.json. No claim of
recovering absent historical bytes is made.

Host reset removed prior /tmp. Restored archive9a77c041-98d5-4eb9-8e72-84765d61cc82,
SHA25624e6573e06942aa780bc189b78ad20062476146204407a999634936b116183d2.
All preserved input hashes verified, with no regeneration. Both engines use the
same restored files in this run. Cross-turn original inode continuity is not
available; current identities are in physical-corrected.txt; prior identities
remain archived. This is bounded evidence, not a full compatibility conclusion.
