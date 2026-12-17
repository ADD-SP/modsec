# T-2145 exact requested production AFTER: ed107

Participating Designer AUTHOR evidence, NOT independent verification.
Actual BEFORE task fork: 763d7dc245c96f0c47c5d949d7848ad4d4161c1e.
New AFTER: ed1078461234ed68da12657323ab3e1ba6ac3415.
Previous AFTER: 502cb1c04aae2fb4a1b1212e846cbf0e9f781f38 (historical only).

## Measured findings

The retained unbound-literal case completes on both but DOES NOT agree:
rule954005 phase1 native juice=plum, Rust juice=empty;
rule954011 phase2 native juice=plum;peel=apple, Rust juice=;peel=.
Fresh GET also retains plum natively but Rust exposes empty. Native additionally
logs rule954006 (&RESOURCE:juice @eq1), Rust does not.
This is not merely a count-message difference at this endpoint. Compared with
502cb, ten configurations changed Rust raw observations (delta-ed107.json).
The 11 ordinary configurations still complete but have observable differences.
Four bound controls and the public reconstruction agree in ordered message
snapshots and completion. Strict execution parity is 5/23. Two direct-empty
configurations reject loading on both (separate matching-rejection result, not
execution parity). Five computed-empty configurations still fail Rust with
MissingVariable then PreviousExecutionFailed; separate dynamic binding scope.
A successful literal-empty native binding was not established.
Native observation assertions:10/10; these assert native behavior, NOT parity.
Host EmptyKey typed assertion:true. Native raw historical repeat:23/23.
See comparison-ed107.json, combined-observations-ed107.json and raw files.
Normalization selects ordered cumulative public message records and separately
retains loading/phase returns; no semantic message omissions or nondeterministic
substitutions. No internal-state inference or full audit/error-log claim.

## Provenance / reproducibility

Prior source-only artifact 788ec6e4-b94a-415f-973c-3473d18832d5 restored under
/tmp; SHA256 5b36c8a9c87e4f06b49f40c3ca4216fb8d8f29b7e55fecb832258a0155a85a49.
Prior physical /tmp files did not survive reset: no cross-turn inode continuity.
All original source/input fixture hashes verify in physical-check-ed107.txt.
Both clients in THIS run read identical shared physical rules/inputs. Public
original physical fixture unavailable; public-unbound remains tracked
reconstruction, not original replay. Historical BEFORE retained unchanged.
Clean source-only disposable clone detached at exact requested SHA, status
empty before/after; product untouched. No product edits/commits. Public C++
m_rulesMessages/processURI(uri,method,version), Rust messages(). Recompiled
both source clients; no archived executable used. Installed unmodified native
runtime ModSecurity v3.0.17(Linux); pkg-config3.0.17. versions-ed107.txt records
only allowlisted tool versions/flags and official tarball hash. Build caches
reused, no uncached claim. Rules reused within input sequence, processes
separate per config; no cross-process persistence claim.

After unpacking under /tmp (absent /tmp/t2145-before link), reproduce:
```
git clone --no-hardlinks /workspace /tmp/t2145-ed107-source
git -C /tmp/t2145-ed107-source checkout --detach ed1078461234ed68da12657323ab3e1ba6ac3415
git -C /tmp/t2145-ed107-source rev-parse HEAD
git -C /tmp/t2145-ed107-source status --porcelain
ln -s /tmp/t2145-ed107-source /tmp/t2145-before
cd /tmp/t2145-pairs
sha256sum -c physical-sha256.txt
cargo build --locked --manifest-path /tmp/t2145-pairs/Cargo.toml
c++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2145-native
bash run-ed107.sh
python3 compare-ed107.py
python3 combined-ed107.py
```

Checks separated: locked Rust client build PASS(rust-build-ed107.txt); C++
source client build PASS(native-build-ed107.txt); paired measurement completed,
assertions as above. No test suite, Clippy, formatting, coverage or Safety claims.
Scope finite synthetic fruit pass/log only; no instrumentation, traffic,
interventions, security research, credentials or production libmodsecurity.
Source-only archive excludes source clone, target, binaries and native stores.
No environment dump or caches. Full prior reports and raw BEFORE retained.
