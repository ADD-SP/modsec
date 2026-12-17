# T-2259 requested final endpoint author comparison

Agent-5339, participating Engineering Designer; NOT independent verification.
This report supersedes CORRECTED.md for latest endpoint only. Previous raw
observations retain their original endpoint labels and are not relabelled.

BEFORE: actual workspace.base d51f6b1e69ef31fa880991cc476f0ba2b0d32a51.
AFTER measured here: 0a0b32d31e3e63b0939ba3576668c4c3206201a6, clean disposable
source checkout /tmp/t2259-current. Primary product untouched. Public Rust
consumer and C++ pkg-config consumer freshly built from preserved source.

24 unchanged ordinary synthetic fruit pass/log configurations, six ordered
transactions per accepted configuration, five public phase snapshots per
transaction. Both clients used the exact same physical .conf/.tsv paths.
BEFORE: native accepts18/Rust5, 13 load differences. AFTER: both accept18,
zero load differences. The previously reported collection-lower residual
persists unchanged: native rule83502 logdata is
`1|ARGS_GET:tray|empty/ARGS_GET:tray`, Rust is
`1|args_get:tray|empty/args_get:tray`. This also persists into later public
message witnesses. Fixture: collection-lower.conf and collection-lower.tsv.
540 common-accept transaction/phase snapshots:525 equal,15 different.
All native expected assertions pass. Rust collection-lower expected messages
fail; remaining expected messages and all API-specific phase-return assertions
pass. These are observable behavior and assertion outcomes, not internal claims.
Normalized comparison preserves message bytes, rule IDs, ordering and transaction
association; public API return conventions are checked separately. No intervention
API, instrumentation, safety work, network, corpus or security testing occurred.

## Reproduction

From this evidence directory:

```sh
sha256sum -c inputs.sha256
git -C /path/to/repository worktree add --detach /tmp/t2259-current 0a0b32d31e3e63b0939ba3576668c4c3206201a6
bash run.sh /tmp/t2259-current reproduced-current /tmp/t2259-bins
python3 compare.py reproduced-current
```

Actual invocation used label current and /tmp/t2259-pairs/bin. compare.py exit0
means report generated, NOT compatibility or assertion success. Raw records:
raw/current. Normalized records/assertions: comparison-current.json and
summary-current.json. Version/allowlisted build settings: versions-current.txt,
run.sh; endpoint in raw/current/endpoint.txt. Rust locked public consumer build
with RUSTFLAGS=-D warnings PASS; native C++17 -Wall -Wextra -Werror public
consumer build PASS, separately recorded in raw/current. Product tests,
Clippy, formatting and coverage NOT run/claimed by this designer.

Full #1078 discussion reread through terminal page (five items). Full public
comment7800172837 body equals preserved source ignoring trailing newline;
public-1078-current-verified.md retains full body. Original fenced/inline public
input provenance and missing historical facts remain in public-extraction.json.
This does not claim reconstruction of unpublished historical full files.

Host reset removed /tmp again. Restored prior combined artifact
42159363-bbd7-49da-85bb-fbd5eee58f8a (SHA256
 eb3cfe6a87622dc6877dc480e5cea3d7b96023fa9b0b625e0c6160a6643506ba).
All preserved input hashes verified without regeneration. Within this run both
engines share restored files; cross-turn inode continuity is unavailable.
Current file identities in physical-current.txt. Installed unmodified public
v3.0.17 used, no independent installed-library byte certification claimed.
Scope is these measured finite inputs, not full compatibility.
