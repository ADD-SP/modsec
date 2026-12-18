# Additional public legal-call evidence for PR #1363

This extends the earlier temporary composed fixture with permanent regressions
inside the shared `message_logging` binary (`detector_round_lifetimes` module).
No production code, dependency, FFI contract or official input is modified.

The public route is Engine loading -> RuleSet transaction -> request-header
phase -> keyed physical header traversal -> multiMatch none/trim/lowercase
rounds -> actual native SQLi/XSS detectors -> ordinary context/TX/message commit
-> observer -> request-body phase. There is no direct private detector call,
mock, result substitution or synthesized log. Two detector-positive inert
classifier samples are never executed or sent anywhere. Negative controls are
fruit, empty slices, initialized non-UTF-8 bytes and an embedded NUL. All are
safe length-delimited byte inputs. Each positive must actually emit detector
messages; each negative must not. The changed positive inputs and fruit assert
six ordinary messages across two physical headers and three distinct rounds.
No new unchanged-round compatibility claim is made for the byte boundaries.

The sequential test repeats all six cases four times (24 transactions), moving
a borrowing Transaction to a scoped thread while its buffers remain live.
The concurrent test shares immutable rules among six barrier-started workers,
each performing eight transactions with yield points (48 transactions). Every
transaction has unique association, per-transaction ordered observer occurrence
and message identity checks, TX counters and a later-phase check. Messages and
observer copies own their bytes; retained values are read after input buffers,
transactions, owned rule source, rules and observer registration are dropped.

## Reproduction

Normal targeted check, preserving inherited Cargo settings:

```sh
cargo test -p modsec --locked --test message_logging detector_round_lifetimes -- --nocapture
```

Native diagnostic check, on the exact published SHA named in the result:

```sh
bash verification/ordinary-message-rounds/detector-lifetimes/run-native.sh /workspace FULL_SHA /tmp/detector-native
```

The recipe adds only native CFLAGS, links ASan+UBSan runtimes to this test
executable, and verifies sanitizer references in the native archive. It records
versions, allowed flag metadata, native source hashes, verbose build commands,
raw output and diagnostics. No target deletion or target-directory override.
Use an independent disposable checkout/job, not concurrent Cargo builds with
different CFLAGS in one checkout. Script failures are failures, never skips.

## Inventory and limits

Direct §6.4 changes: none; this increment changes only tests and diagnostic
recipe. Indirect objects remain `modsec::detector::detect_sqli`,
`modsec::detector::detect_xss`, their unsafe extern declarations/calls, the C ABI
bridge and pinned vendored native entry paths. Each is exercised through the
same public request-header path for positive, negative, empty and byte inputs,
repeated ownership destruction and bounded concurrent schedules. No change to
Send/Sync implementations or lifetime/ABI contracts. Other project unsafe
objects remain outside this changed path as documented in the parent report.
§6.2: no direct/transitive/build/dev dependency additions or upgrades; unchanged
Cargo.lock and native pinned sources. No new dependency admission event.

Native ASan+UBSan do not instrument Rust or all system libraries. No Miri/native
FFI equivalence, arbitrary schedule, universal pointer non-retention, invalid
native return injection, comprehensive native-path coverage or safety proof is
claimed. Existing classifier unit tests separately cover native-result error
mapping. This fixture is not a v3.0.17 compatibility comparison and does not
close the parent gap. Exact-head independent Safety/review remain merge gates.
