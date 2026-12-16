# T-1743 author-side paired §5.5 evidence

Participating designer agent-4153; **not independent verification**, no product/repository edits. Exact Rust revisions actually checked out and measured:

- Fork/before: `40053c237bb0751ea4a1d1b4020f764e2fd68432`.
- Assigned checkpoint/after: `037e4ad3961776b06065cf5853cccf32cf848ebe`.
- Native observations reused unchanged from my own earlier source-only artifact `98d51d25-d5a6-48b2-b88c-5c59ec83fc66`, SHA256 `c857f6c357cc6ad1c82c33ee3757edbbca00ce370fa9edaf3ecd0ab1ac68db14`. No native case was re-executed in this paired study and no other studies were retrieved.

## Finding / root-cause grouping (OPEN)

Physical terminal continued `msg:'bilberry-7!"` from #878 public comment 7766516036. Native effective getter and actual host/retained messages append **child ending + every Include ancestor ending** (inner to outer). The after checkpoint repairs only immediate-parent ending when the child's own ending is empty. This fixes 6 of these 72 accepted groups; 30 remain different (details in `after.comparison.tsv` and `.differences.json`). Do not close the broader terminal-include gap from this evidence.

| Input | Native hex label | Before hex label | After hex label |
|---|---|---|---|
| Child EOF, parent EOF | `62696c62657272792d372122` | same | same |
| Child EOF, parent LF | `62696c62657272792d3721220a` | `62696c62657272792d372122` | same as native |
| Child EOF, parent CRLF | `62696c62657272792d3721220d0a` | `62696c62657272792d372122` | same as native |
| Child LF, parent LF | `62696c62657272792d3721220a0a` | `62696c62657272792d3721220a` | same as before, still different |
| Child EOF, middle EOF, root LF | `62696c62657272792d3721220a` | `62696c62657272792d372122` | same as before, still different |
| Child LF, middle CRLF, root LF | `62696c62657272792d3721220a0d0a0a` | `62696c62657272792d3721220a` | same as before, still different |

All differences are actual effective labels AND delivered/retained bytes, not merely internal representations. Complete quoted controls, direct-file endings and memory-without-Include controls remain equal. Earlier static labels, real ordered logdata/TX readback and physical declaration locations remain unchanged in the measured inputs. Each revision: 72 accepted groups, 5 expected unknown-action rejections, 216 fresh transactions. Before: 36 groups label/host/retained-equal; after: 42 equal. All 72 groups preserve stage completion and initial/fresh PUT equivalence. Tables classify differences explicitly, not as test passes.

### Genuine contradictory original positive

The **same exact child EOF + parent LF** is separately loaded by `--assert-original-no-newline`. Its original no-newline assertion is preserved verbatim in `probe.rs`, not weakened or silently changed. Before prints `...2122` and passes (exit 0); after prints `...21220a` and fails that assertion (exit 101). Raw `.original-assert.stdout/.stderr/.exit` preserve both outcomes. Native's prior getter/host/retained results are `...21220a`; the before positive contradicts the measured reference for this physical input. This intentional failing historical assertion does not mean the after behavior is wrong on this central case. The full fresh transactions still run separately without this assertion aborting later coverage.

### Ordered downstream observations

For rich PUT: rule IDs 91401,91402,91403,91405,91404; labels apricot,fig,grape,terminal bilberry label,pear; data apricot,apricot-fig,apricot-fig,apricot-fig-pluot,apricot-fig-pluot. GET IDs 91402,91403,91404 and data -fig. Third transaction PUT repeats first. Rust additionally reads `tx_get("fruit")` after headers/body and observes apricot-fig-pluot / -fig / apricot-fig-pluot. Native downstream phase-2 pear logdata is the actual corresponding rule readback, not a guessed TX state. Native does not expose the Rust TX read API; no invented equivalent is claimed.

Native public metadata is `RuleWithActions::msg(&tx)`; Rust is `RuleSet::rule_label`. Host callbacks and retained message lists are separately measured on both. Rust source receipt bytes are checked against exact shared files; file-mode message-context paths/lines equal native retained provenance. Minimal terminal line 2, rich included child line 1, rich direct line 6. Native memory load receives reference path but Rust `Engine.load` does not; memory source provenance equality is not asserted (its comparison-table origin flag means not applicable).

All 5 fruitAction inputs reject with no transaction execution. Rust file paths are `SourceError::RuleAt` with physical unknown-fruit-action.conf, `LoadErrorKind::Unsupported`, line 2; memory returns typed LoadError of the same category/line. `diagnostic_range=None` is recorded honestly: no Rust column/range claim. Native public string reports physical child line 2 and action diagnostic; native has no Rust typed category.

## Reproduce (source-only)

Archive includes `native-study/` with original executable C++ **source**, generator, exact fixtures and raw native results. No compiled executable/library/cache is included. These are only locally generated inert fruit labels and pass/log actions, with no networking, disruptive actions, instrumentation or external paths.

1. Extract archive. Restore `native-study` at `/tmp/t1743-native-study` (original absolute Include paths are already in fixtures). This preserves exact original byte identities without regenerating or rerunning native cases. Verify `(cd /tmp/t1743-native-study/fixtures && sha256sum -c SHA256SUMS)`.
2. From an accessible repository containing both revisions:

```sh
mkdir -p /tmp/t1743-pair/evidence
git worktree add --detach /tmp/t1743-pair/before 40053c237bb0751ea4a1d1b4020f764e2fd68432
git worktree add --detach /tmp/t1743-pair/after 037e4ad3961776b06065cf5853cccf32cf848ebe
cp evidence/*.* /tmp/t1743-pair/evidence/  # top-level regular source/result files only
for v in before after; do
  cp evidence/probe.rs /tmp/t1743-pair/$v/crates/modsec/examples/t1743_participating_pair.rs
done
bash /tmp/t1743-pair/evidence/run-rust.sh /tmp/t1743-pair /tmp/t1743-native-study/fixtures/manifest.tsv
python3 /tmp/t1743-pair/evidence/compare.py /tmp/t1743-native-study/native.stdout
```

For another scratch fixture location run `generate.py NEW_SELF_CREATED_DIR` (rewrites absolute Include paths) and the public native client per native `run.sh`; rerun Rust against that exact manifest too. `compare.py` intentionally verifies source receipts are within the original scratch fixture root; update its local-root check for relocation. Do not compare old native source path bytes against relocated Rust paths. No arbitrary files should be loaded.

Commands: `RUSTFLAGS='-D warnings' CARGO_TARGET_DIR=/tmp/t1743-pair/target-VERSION cargo build --locked --offline -p modsec --example t1743_participating_pair` in each detached scratch checkout; then direct executable invocation with the same physical manifest. Cargo.lock unchanged and identical SHA256 on both. Toolchain/allowlisted settings recorded in `provenance.stdout`; Rust 1.100.1, Cargo 1.100.1; native 3.0.17. No dependencies were introduced or upgraded.

## Separate check record

- Rust build: both exact revisions, locked/offline, separate fresh target directories, `-D warnings`: exit 0. Native build reused exit-0 original record, not repeated.
- Consumer execution: both exact revisions: exit 0, 77 load groups. Python paired comparison/known-answer assertions: exit 0, with explicit unresolved compatibility counts above.
- Original no-newline assertion: before exit 0, after intentional exit 101; preserved, paired and explained above.
- Workspace/unit/integration tests: not run; this assignment is the scratch public consumer measurement, not an author test replacement.
- Clippy: not run. Formatting: not run. Neither inferred from build/consumer execution.
- Initial client used default Rust connection/protocol metadata; its successful raw measurements and client are retained in `initial-default-connection-inputs/`. Corrected final client supplies loopback strings/ports and HTTP/1.1 protocol equivalent to native's processURI version 1.1; both Rust runs/builds were repeated, outputs unchanged. Public API sequence is construct request → process_connection → process_request_headers → process_request_body; native sequence is transaction → processConnection → processURI(uri,method,version) → processRequestHeaders → processRequestBody. No false assertion of identical API call shapes.

## Scope, limitations and §6.4

This archive is author-usable §5.5 evidence, not a Git change or gap closure; active author must preserve it and permanent regressions in Git with bilingual docs. Exact measured after head is NOT a later author head or current-main verification. Ordinary spaces, memory Include, trailing declarations, response/audit phases, persistence and unrelated errors are outside this study. Do not infer acceptance or compatibility there.

No product/source/unsafe/FFI change in this study. The paired production delta is 35 added safe lines in Engine's terminal suffix handling; no project-authored unsafe object is directly modified. Actual changed suffix bytes flow into labels and existing observer delivery, demonstrated here. This is **not** independent §6.4 evidence or a finding that indirect objects are unaffected; author/Driver must scope any affected existing unsafe objects on the actual final diff. No safety testing was performed.

Native source/license/advisory limitations are unchanged from native README: local release/source/header/library identity and license/security documents checked, no comprehensive offline advisory inventory, no online advisory lookup or clearance claim. No new Rust dependency admission. No full environment or sensitive configuration captured.
