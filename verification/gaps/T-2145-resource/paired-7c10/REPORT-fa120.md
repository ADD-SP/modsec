# T-2145 source-only paired author evidence: corrected request endpoint

Participating Engineering Designer, NOT independent verification.
BEFORE actual task fork: `763d7dc245c96f0c47c5d949d7848ad4d4161c1e`.
New AFTER: `fa120aadcfaf46253df66bbe9c61f3ae7e9e33ff`.
Prior AFTER: `7fa608cfb4205b94ce035a459ddbf58a606827d4`.
This report supersedes any assertion that the new production checkpoint has
measured compatibility across ordinary unbound RESOURCE assignment.

## Actual results versus assertion results

New checkpoint accepts/completes ordinary unbound writes but silently drops
them on these inputs. Installed unmodified v3.0.17 retains observable values.
In `unbound-literal`, tx0 POST phase1 native logs rule954005
`pulp=;juice=plum`, rule954006 `juice count1`, then rule954008
`pulp=;juice=plum`; Rust logs rule954005 and rule954008 with empty juice and
omits rule954006. Phase2 native logs `juice=plum;peel=apple`, Rust logs
`juice=;peel=`. Subsequent GET sees native juice=plum and Rust empty.
These are public rule messages, not internal-state inference.

Native unbound TX RHS likewise exposes plum. Seeded colon/dot RESOURCE RHS
exposes pulp=pear;juice=pear, versus empty values on Rust. Missing RESOURCE
RHS exposes empty juice on both but native fires count1, Rust does not.
Later nonempty fruit-box binding hides native earlier unbound values;
fresh unbound transactions expose those native values again. PUT-bound
control in switching sequence remains distinct. The full ordered snapshots
at every phase are retained, including cumulative repeated messages.

Strict completion + ordered-message parity: **5/23** configurations:
public-unbound tracked reconstruction and four bound controls. **11/23**
ordinary configurations mismatch: late-colon, late-dot, late-literal, late-tx,
seeded-colon, seeded-dot, switch, unbound-colon, unbound-dot, unbound-literal,
unbound-tx. The original public tracked reconstruction matches because its
particular missing-value assignment is not a sufficient discriminator of
retained unbound present-empty state; expanded count checks are material.

**5/23** computed-empty-key configurations separately fail on Rust with
MissingVariable(absent), followed by PreviousExecutionFailed; native completes.
This remains separate dynamic-empty binding scope (#1031), not an ordinary
unbound fix claim. **2/23** direct-empty configurations reject loading on both;
matching rejection is not counted as executed parity. Successful explicit
literal-empty binding was not established. Host Rust bind_resource("")
returns typed ResourceBindingError::EmptyKey and leaves rule binding None
(assertion true); native has no equivalent typed-host comparison.

Native actual-observation assertions: **10/10 pass**; these explicitly assert
native retained values/counts, NOT compatibility. All **23/23 native raw
outputs** exactly repeat historical BEFORE native outputs. Normalization only
selects ordered record lines, retaining rule/transaction/phase associations;
load and phase returns are stored separately. No nondeterministic replacements.
`comparison-fa120.json` distinguishes loading, completion, and parity;
`combined-observations-fa120.json` retains BEFORE failure classes, new AFTER
failure classes, counts and a diagnostic ignoring count messages (NOT parity).
Historical BEFORE and prior AFTER outputs/reports remain unchanged.

## Provenance, reproduction and limitations

Primary product untouched. Clean disposable source clone from authorized
/workspace, detached exact SHA above; clean status before and after builds.
Build uses ordinary caches, not claimed uncached. Both clients freshly compiled
from retained source; no archived binaries, instrumentation or modified native
library. Native runtime identifies ModSecurity v3.0.17 (Linux), pkg-config
3.0.17 with -I/usr/local/include -lmodsecurity. Exact tool/compiler versions,
flags and release checksum in versions-fa120.txt. No full environment captured.

Original /tmp files were lost across reset(s); restored this turn from source-only
artifact f33c4008-ef7d-4b24-b0b4-1f51476b5d6c (SHA256
946b0d002a713a2f78e93be0f9c389e61e6bbfac70acb7456b7e8f53c3eb381c).
No original inode continuity is claimed. All preserved rule/input/client hashes
verify in physical-check-fa120.txt. Within this new measurement both engines
read SAME restored physical files, not separate copies/similar rules. The
original public fixture was unavailable: public-unbound is tracked reconstruction,
not original-physical-fixture replay. Full public comment is retained in
public-7794122010.txt and original provenance/limitations in README.md.

In a fresh local environment unpack this source-only directory at /tmp, then:

```
git clone --no-hardlinks /workspace /tmp/t2145-fa120-source
git -C /tmp/t2145-fa120-source checkout --detach fa120aadcfaf46253df66bbe9c61f3ae7e9e33ff
git -C /tmp/t2145-fa120-source rev-parse HEAD
git -C /tmp/t2145-fa120-source status --porcelain
ln -s /tmp/t2145-fa120-source /tmp/t2145-before
(cd /tmp/t2145-pairs && sha256sum -c physical-sha256.txt)
cargo build --locked --manifest-path /tmp/t2145-pairs/Cargo.toml
c++ -std=c++17 /tmp/t2145-pairs/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2145-native
bash /tmp/t2145-pairs/run-fa120.sh
python3 /tmp/t2145-pairs/compare-fa120.py
python3 /tmp/t2145-pairs/combined-fa120.py
```

Do not redirect an existing historical source checkout. Reproduction uses
Cargo.lock retained with external client. C++ uses public tx.m_rulesMessages
and processURI(uri,method,version); Rust uses public tx.messages(). Source
records ordered request methods/URI/version and phases. Ruleset reused for
fresh transactions per configuration; separate process per configuration.
Only finite ordinary synthetic fruit pass/log inputs, no sockets, traffic,
interventions, instrumentation, security work or real policies. No full audit
or error-log conformance claim. Stderr retained separately.

Build results separately: Rust external client locked build passed
(rust-build-fa120.txt); native client build passed (native-build-fa120.txt).
Observation assertions as above, host assertion true. No cargo test suite,
Clippy, formatting, coverage or Safety command/result is claimed. Product code,
dependencies and Git commits unchanged. Package excludes builds, source clone,
native binary and persistent stores; screened text-only allowlisted files.
