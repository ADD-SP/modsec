# Load-only milestone: c9982818db73d37b48178344b883733fc2da0f5a

Status: **observed load capability only; startup/applicability pending**. This is not the §2.2 phase-switch milestone and makes no claim that a full CRS profile is operational.

## Public evidence and scope

This report records the public merged evidence in PR #490 (report 7744873308) and PR #572 (report 7744849574), for the fixed Rust revision `c9982818db73d37b48178344b883733fc2da0f5a`. PR #490 is the Rust load-only receipt; #572 is the native comparison. Treat the reports as separate evidence, not as a single transaction parity run. The milestone includes those reports' declared included PRs; inclusion establishes provenance, not coverage beyond the observations below.

The Rust observation is 29 source-read receipt records (ordered file-read occurrences) for its reported profile. The native observation is a return count of 854 from the native loader. These are unlike quantities: 29 is not a rule count, unique-file count, or proof of semantic application; 854 is not a count of Rust records or a count of behaviorally equivalent rules. Neither establishes complete configuration, successful applicability/startup, or transaction behavior.

The milestone merge is PR #490: its first parent is `f6df7aaa1b16534b1903906dc9a1118d83d29779`, and its merged commit is `c9982818db73d37b48178344b883733fc2da0f5a`; the PR head is distinct (`5c14c82f029c395606043480205f9dcdc2835acc`). The reproducible included-PR change set is the bounded first-parent range after that parent through the milestone: PRs **#570, #572, #571, #552, #530, #566, #569, #545, #560**, in that order, as confirmed by `git log --first-parent --oneline f6df7aaa1b16534b1903906dc9a1118d83d29779..c9982818db73d37b48178344b883733fc2da0f5a`. This is the task-defined complete included-PR range; it is not asserted to be an external list transcribed from the unavailable report artifact. Specifically, report 7744873308's artifact provenance / declared list is **unavailable**: the referenced artifact is not present in the checked-out public documents or retrievable evidence available for this work, so we cannot reproduce that portion of the original report. PR #572 is in the bounded range and is a prerequisite loader milestone; ancestry alone does not claim every PR was exercised.

The #490 report's profile was a generated root retaining the setup example and including 27 rule files in a declared lexical order. It points to public check artifact `c1c77705-94b2-4598-9649-a8b04fe37ec0` (check `c872b5bc-e735-4aaa-9575-d335b45689d4`) for exact generated profile/configuration paths, hashes, environment and command lines. That artifact is not available in this checkout, so those exact historical profile commands, environment values, and full included-PR list cannot be independently transcribed or reproduced here. Do not invent them. Separately, the checked-in public loader smoke test is reproducible on a checkout with the pinned CRS tree at `/opt/owasp-crs-4.31.0`:

```sh
cargo test -p modsec --locked --test crs_startup_syntax \
  public_loader_smoke_for_intact_setup_and_lexically_included_rules \
  -- --ignored --exact --nocapture
```

This test constructs a temporary root with `Include /opt/owasp-crs-4.31.0/crs-setup.conf.example` followed by `Include /opt/owasp-crs-4.31.0/rules/*.conf`, then calls public `Engine.load_file`; no environment variable is required by the test. It is a current checked-in smoke procedure, not evidence that the historical 29-record profile or exact recorded source/configuration has been reproduced. The milestone test exercises loading only, not transactions. PR #572's separate native commands (`g++ /tmp/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/native_compare`; `/tmp/native_compare /tmp/fruit-nest/root.conf`) and Rust command (`cargo run --locked -p modsec --example receipt_compare -- /tmp/fruit-nest/root.conf`) concern a nested synthetic fixture, **not** the CRS profile, and are retained solely as historical #572 evidence.

The exact historical bilateral procedure for the CRS profile is not available in the checked-in/publicly retrieved evidence here; do not claim the checked-in smoke command reproduces it or substitute #572's fixture commands. See the public reports [PR #490](https://github.com/ADD-SP/modsec/pull/490) and [PR #572](https://github.com/ADD-SP/modsec/pull/572). No scenario contents were accessed and no transaction was run for this documentation update.

## Limits and outstanding gaps

The evidence concerns only its stated load profile and source identity. CRS tree contents were available at `/opt/owasp-crs-4.31.0`, but the export lacked Git metadata; the expected CRS commit `af4996c059bb1bdfc269f685b5c816d33027f242` was not independently verified. The native v3.0.17 archive hash and runtime/pkg-config identity were verified. The reports do not establish that effective setup/profile is complete, that all intended files/configuration are included, or that source revision/configuration agree between Rust and native beyond their recorded observations. They do not establish semantic coverage of loaded declarations, runtime applicability, or CRS request/response behavior. Startup/applicability remains pending. Earlier reports remain historical evidence and are not superseded as transaction evidence.

No §2.2 switch is claimed: this evidence does not establish complete CRS loading with effective configuration, full official test execution, or a complete traceable difference/gap inventory on one fixed mainline SHA.
