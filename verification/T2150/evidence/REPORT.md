# T-2150 completed paired author measurement

Measured by participating Designer agent-5099; **not independent evidence**.
The original BEFORE README remains unmodified for provenance.

## Endpoints and result

- BEFORE actual task workspace.base: `d0797e29701d72374e6b1fddef128191574164eb`.
- AFTER requested production checkpoint: `5040d4a221ada3688a7a80cc16bcd7014de8fe8f`.
- AFTER background execution: job `job-0000000000004039`, succeeded, exit 0.
  Git HEAD was asserted equal to requested SHA before compiling the public client.
- Reference: unmodified installed ModSecurity v3.0.17, pkg-config version 3.0.17,
  prefix /usr/local; runtime `ModSecurity v3.0.17 (Linux)`. See versions.txt for
  allowlisted compiler versions and official archive SHA-256.
- 11 configurations × 9 ordered fresh transactions, 99 pairs at each endpoint.
  BEFORE: 85 equal, 14 unequal ordered message/data projections.
  AFTER: 99 equal, 0 unequal. No newly unequal rows. Repeated reference
  deterministic projections are identical. comparison.json enumerates rows.
- All configurations loaded; native stage returns were 1 and Rust outcomes
  Continue. Adapter discriminators and explicit reference known-answer assertions
  passed at both endpoints. Assertion success is separate from message equality.

The original public example now emits ordered fruit data `n=1;capture=quince`,
`n=2;capture=QUINCE`, `n=3;capture=quince`, then final data
`n=3;capture=quince`, matching reference. BEFORE omitted the third fruit message
and ended with `n=2;capture=QUINCE`. Scalar/mixed cycles and altered lychee labels
also now match, including capture and sequenced RHS/path witnesses across
phases 1,2,3,5. Miss/fresh transaction isolation, unchanged/identity/lowercase,
repeated lowercase, failed-uppercase and final-only controls remain matching.

## Exact retained inputs and reproduction

BEFORE retained archive: `0b5f82d4-e5eb-42c4-ae0d-31cfb5efa70d`.
The AFTER job restored that archive without regenerating rules or transactions.
Within each run both clients opened the same shared physical fixture files.
Across disposable workspace resets, original physical inodes were not retained:
AFTER used restored **byte-identical** files, not the original inodes. This is
an explicit limitation relative to the requested cross-turn physical retention.
All hashes in inputs.sha256 were verified again after extraction of the combined
archive. No BEFORE measurements were repeated or replaced.

In a disposable clean source clone, for each endpoint:

```sh
git clone --no-hardlinks /path/to/source /tmp/replay
git -C /tmp/replay checkout --detach <endpoint-SHA>
(cd evidence && sha256sum --check inputs.sha256)
bash evidence/reproduce.sh /tmp/replay <endpoint-SHA> <before-or-after>
python3 evidence/compare.py
```

Use a different disposable clone per endpoint; retain the same evidence directory.
The script copies the source client into an example slot in the disposable clone,
not production. Rust build: `RUSTFLAGS='-D warnings' cargo build --locked -p modsec
--example t2150_pairs`, isolated CARGO_TARGET_DIR. C++ build: `g++ -std=c++17
-Wall -Wextra client.cpp $(pkg-config --cflags --libs modsecurity)`. Exact commands
are in reproduce.sh. Both AFTER builds passed; logs are separate. No Cargo test,
Clippy, formatting, coverage or safety checks were run by this measurement.

## Records and scope

client.rs/client.cpp are compiled source clients, not archived executables.
`*.raw` retains ordered transaction, stage and public message/data records;
`*.normalized.json` retains exact ordered message/data grouped by configuration
and transaction ordinal. No sorting, deduplication or value rewriting. Native
stderr retains existing engine logs with timestamps/unique IDs; these complete
log strings were not asserted equal. The compared projection is public
m_rulesMessages message/data versus Rust messages() message/logdata, plus explicit
host stage-success assertions; it is not full log/metadata compatibility.
Fixture/source files, versions, commands and observed records were screened;
only local fixed ordinary synthetic fruit pass/log data and allowlisted tooling
information are included. No binaries or process environment dumps are archived.

No production edits, instrumentation, network traffic, interventions, security
tests, suites or corpora. No phase4 message witness, error/audit sink, extension,
connection-variable, concurrency, persistence, chain or general ordering claim.
This bounded author comparison does not prove complete compatibility and does
not replace the required independent review/verification.
