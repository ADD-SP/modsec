# T1906-LATE-P2-LOAD-001 — ordinary rule before a later phase-2 default

**Category/status:** loading + execution semantic difference; fixed in this PR's ordinary loader, pending independent post-fix re-verification. **Observed revision:** independent characterization at integrated `b15643de8e9cd2d60ce5624d68589f2fde95ea33` (public #943 report comment `7779695076`); participating paired rerun against Rust `a84f5d86a9169f13cbe618b82816d7f04e77407e` (archive below). These are distinct measurements and the latter predates the test-matrix-only change in PR #955.

## Exact minimized source and execution

`combined.conf` is the exact four-line original public fixture; `00.conf` + `01.conf` are the same bytes split at the original boundary. `inputs.txt` is the identical, local synthetic input source. Do not regenerate these fixtures. The supplied replay archive contains the clients, all fixture/control bytes, exact commands and raw output.

Original rule and later phase-2 default:

```apache
SecRuleEngine On
SecRule REQUEST_HEADERS:X-Fruit "@streq pomelo" "id:990671,msg:'late-two-omitted-action'"
SecDefaultAction "phase:2,pass,log,t:lowercase"
SecRule REQUEST_METHOD "@streq GET" "id:990699,msg:'method-control',phase:1,pass,log,t:none"
```

On unmodified ModSecurity v3.0.17, ordinary combined load succeeds; the ordinary split route succeeds for both ordered loads (`1,1`). Rust `Engine.load` and `Engine.load_sources` ordinary combined and split routes reject with `rule requires phase:1 and pass or deny`. Moving the same phase-2 default before the rule makes native and ordinary Rust accept. Adding explicit local `pass,log` also permits admission. These are loading observations, not errors inferred from phase results.

For accepted configurations, the supplied public-consumer replay uses the same fresh transactions `pOmElO / aPrIcOt / pOmElO / pomelo / POMELO`, with inert local `GET /orchard`, `Host: fruit.invalid`, `X-Fruit` values and empty bodies. `pomelo` matches inherited phase-1 rule 990671; mixed/upper case and apricot do not. The phase-2 lowercase default does **not** transform this implicit phase-1 rule. Every accepted route is evaluated through phases 1–5; ordered retained IDs/messages are captured at each phase. On jointly accepted configurations the report records identical snapshots. These outcomes concern only retained rule labels/messages; interventions, status changes, audit sinks and non-label message fields were not measured.

## Replay evidence

- Public original independent characterization: #943 public report/comment `7779695076`, tested integrated head `b15643de8e9cd2d60ce5624d68589f2fde95ea33`; native source was unmodified installed v3.0.17. It states 17 config families, 34 native processes (33 accepted), 157 native fresh transactions, 85 Rust routes (54 accepted), and records the exact original plus three separately scoped boundaries below. The complete original replayable corpus was recovered from public appendix #7780535227 and is preserved at `verification/fixtures/T1906-original-public-replay.tar.gz` below; its provenance and the limits on historical Rust raw output are explicit in the archive README.
- Participating designer source-only paired archive: `verification/fixtures/T1915-paired-replay.tar.gz`, SHA-256 `7c54efd6ea2dabb9dbc60488e3973741e34491090d59bdb9518bd91445ac492c`. It includes `README.md`, both source clients, exact fixture bytes/inputs, commands, provenance, raw native and Rust stdout/stderr, and normalized observations. Measured Rust revision is exactly `a84f5d86a9169f13cbe618b82816d7f04e77407e`; native is the unchanged installed v3.0.17. Use archive commands verbatim and do not execute any archived binary (none is included).
- `paired-normalized.json` is copied from that archive. `combined.conf`, `00.conf`, `01.conf`, and `inputs.txt` here are byte-for-byte copies of its `late-p2-omitted` source fixture.
- Historical original §5.5 root record remains `T1867-LATE-DEFAULT-001`; its permanent native sources and characterization are retained under `verification/gaps/T1867-LATE-DEFAULT-001/native/`. The full original public T1906 corpus (all 17 families, 34 literal split files, 17 joined files, exact inputs, unchanged public report and appendix, original clients, commands, raw unmodified-v3.0.17 native observations and comparison ledger) is now preserved at `verification/fixtures/T1906-original-public-replay.tar.gz`, SHA-256 `51d4c31d759186da9ffa6e4fd191e7908bcb379854b26b422f5379cdd4de8e36`. Its source-only recovery and native replay are documented inside `t1906-recovered/README.md`; historical Rust observations are explicitly public transcriptions, not recovered raw output or new measurements. The separate paired archive contains current-at-that-time Rust and native raw observations on identical variants. The recovered corpus preserves the original §5.5 case inputs, native results, public historical Rust observations, sources and replay commands as permanent regression/evidence; it does not fabricate unavailable historical raw Rust output or claim a fresh Rust measurement. This T1906 entry adds the new phase-2-default scope; it does not supersede or rewrite the earlier cases.

## Controls, limits, and adjacent records

The paired replay covers early/late declarations, phase-1/phase-2 defaults, omitted and explicit local `pass,log`, local `nolog`, `t:none`, negative and positive fruit labels, no-default, joined/split files, and fresh transaction repetition. A phase-2-only lowercase transform must not leak into implicit phase 1. See archive `paired-summary.txt`, `paired-normalized.json`, `t1915/commands.txt`, and `t1915/rust-commands.txt` for route-level outcomes and commands.

Separate observations, not attributed as fixes or included in this issue's resolved scope:

- `T1906-NO-DEFAULT-LOAD-001` — native accepts an omitted-action rule with no default; Rust ordinary APIs reject missing phase/action. Implicit native rule does not match tested values; native default-action behavior was not exercised. A locally explicit phase-1 pass/log rule is the control. **Unresolved; outside this fix.**
- `T1906-SPLIT-DUPLICATE-LOAD-001` — native accepts repeated phase-1 defaults across ordered split native loads; Rust `load_sources` rejects duplicate phase-1 default. Joined combined files reject on both. Do not generalize split load behavior to joined files. **Unresolved; outside this fix.**
- `T1906-COMPOSED-SCOPE-001` — scoped composed loader rejects phase-2 and nolog defaults (including a single combined physical file) by its declared supported-default restriction; ordinary native and Rust routes accept applicable cases. This is a loader scope boundary, not an ordinary-loader guarantee. **Unresolved; outside this fix.**
- Concurrent #942 explicit-phase transforms and #949 retained logging remain outside this implementation claim.

## Reproduction commands and current implementation checks

Paired characterization commands are preserved in the archive README; no claim that the participating archive independently reran the Rust regression suite. On this PR, ordinary loading/evaluation regression commands and outcomes are listed in PR #955. This is Phase 1 evidence, not full compatibility proof. No production FFI or unsafe code was edited; §6.4 indirect-impact scope was assessed as none because the change remains in safe compiler/loading/evaluation logic and does not alter unsafe object contracts or call paths.
