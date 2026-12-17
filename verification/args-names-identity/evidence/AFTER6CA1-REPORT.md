# T-2250 author-support BEFORE / AFTER evidence

Participating Designer agent-5325; NOT independent review or independent verification.
BEFORE endpoint: actual task fork `0ae7ec1ad6fd6aff7562a0c217ba2e10e0f8afd9`.
AFTER endpoint requested by author: `6ca1befefe98e460f4d45251a44b57249cd65d74`.
AFTER clean disposable shared clone `/tmp/t2250-after-5325`, checked exact HEAD and clean status before copying scratch public client. No product edits or commits.

## Measurements and findings

Warnings-denied locked Rust public-client build PASS; C++17 public-client build PASS. All fixed fixture executions exit 0; comparison program PASS (includes positive/negative public reproduction and method/URI and fresh-negative controls). Native public `m_rulesMessages` read with actual processURI(uri,method,version), Rust public tx.messages(). Native freshly rebuilt and rerun on AFTER restored shared physical files: stdout byte-equal to retained native BEFORE for public, matrix and altered fixtures. Thus comparison reuses identical native stdout, not an assumed native result.

Public exact224700–2 reproduction is fixed: AFTER both final IDs224700,224701, exact ordered message/logdata parity; negative remains empty. BEFORE was224700,224702 on Rust. See original REPORT.md and public1074-discussion.json for original public counterexample provenance.

Broader ordinary fruit controls still DIFFER: each matrix native1680 / Rust1646 cumulative records; BEFORE796 keyed differences(576 final), AFTER753(544 final). Repeated snapshots are not distinct cases. Original assert_controls.py after FAILS on first combined-bare-last assertion, not a harness/build failure.

For upper-mixed-lower transaction query RAMBUTAN, RamBuTan, rambutan; body reversed:

* rule225009 bare ARGS_NAMES,t:lowercase phase1: native `ARGS_NAMES:rambutan=rambutan`, Rust `ARGS_NAMES:RAMBUTAN=rambutan`. Later TX exact witness225013 is missing Rust,225012 is spurious. Combined bare retains first source candidate on Rust, rather than native last successful original candidate.
* rule225033 literal ARGS_NAMES:RamBuTan,t:lowercase: native `ARGS_NAMES:RAMBUTAN=rambutan`, Rust `ARGS_NAMES:RamBuTan=rambutan`. Native later witness225036 versus Rust225035. Literal selector spelling is not source identity.
* rule225051 literal ARGS_NAMES:rambutan,no transform,@streq RamBuTan: native `ARGS_NAMES:RamBuTan=RamBuTan`, Rust `ARGS_NAMES:rambutan=RamBuTan`. This rules out blindly choosing the first selected field: first *successful operator candidate* is needed.
* literal GET and POST variants retain analogous mismatches; altered Lychee fixture repeats. Full keyed raw and normalized comparisons retain all phase/source/reversed/isolated controls. Pre-existing ARGS_GET argument-value prefix mismatches remain separately visible, not proposed in scope.

## Design evidence (no product implementation)

Read-only source inspection of AFTER evaluate.rs: matched-name branch for bare combined ARGS_NAMES now derives original value, fixing the one-name public example. However bare_argument_name_collection retention condition covers only GET_NAMES/POST_NAMES, not combined ARGS_NAMES, matching observed first-vs-last failure. For literal name selectors the default matched_name remains selector text. A straightforward safe-Rust path appears available: carry untransformed name candidate as source identity for all three name families' literal selectors, retain the first successful literal candidate, and retain last successful bare candidate. Do not select source identity by transformed equality or by selector spelling. Tests must confirm this; no claim of an implemented/proven solution, no regex/union/chain/multiMatch generalization.

## Reproduce and limits

Original REPORT.md explains normalization and coverage. Extract this source-only bundle into /tmp; provide repository containing endpoints. For AFTER:

```
git clone --shared --no-checkout /path/to/repository /tmp/t2250-after-5325
git -C /tmp/t2250-after-5325 checkout --detach 6ca1befefe98e460f4d45251a44b57249cd65d74
bash /tmp/t2250-pairs-5325/reproduce.sh /tmp/t2250-after-5325 6ca1befefe98e460f4d45251a44b57249cd65d74 after
python3 /tmp/t2250-pairs-5325/compare.py
python3 /tmp/t2250-pairs-5325/assert_controls.py after # currently FAIL, deliberately retained
```

Fresh native AFTER recheck commands: compile client.cpp per reproduce.sh; run /tmp/t2250-native-5325 "$p/$x.conf" "$p/$x.tsv" for x=public,matrix,altered, retaining stdout/stderr; cmp stdout with $x.native.raw. See native-after-recheck.txt and *.native-after.raw/stderr.

CRITICAL continuity limit: original /tmp physical files did not survive turn reset. Restored byte-exact source/input archive675e1805b24448a693303657a163e80f5b53446ba717959063d9a2526780e9c3; original inode continuity cannot be claimed. physical-inputs.after.json verifies hashes against original manifest and records current device/inodes. Rust AFTER and fresh native AFTER consumed same restored physical files, not separately generated/copied rule inputs. Do not rerun generate.py over preserved inputs. BEFORE evidence is retained unchanged except derived summary and normalization regeneration; original report remains labeled BEFORE.

Allowlisted environment only in provenance.before.json and provenance.after.json. Both verify481 source/header files against official release archive and installed/build-tree library equality; pkg-config/runtime3.0.17. No environment dump or sensitive data. Raw stdout/stderr screened: only finite synthetic transactions, rule logs, expected compiler diagnostics. Native stderr contains nondeterministic dates/IDs; not normalized as semantic rule messages. No full audit/error-log parity claim. No suite, Clippy, fmt, coverage, safety, network, intervention or security testing. No production dependency changes or instrumentation.
