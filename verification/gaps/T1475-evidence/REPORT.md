# Participating author-side value selector comparison

## Subject and provenance

Actual task T-1475 `workspace.base` obtained with `get_task`: `5db07e1b7d3923ae5259ce32b420a0d82836f372`; checkout HEAD matched before and after. This is a participating designer's author evidence, not an independent review. No product edits, commits or PR. No private independent-verification material consulted.

Read original checked-in T1435 C++/Rust source and fixtures; copied them into `original/` together with their historical outputs for preservation only. Did not execute any archived binary or script. Recompiled the checked-in C++ and Rust client sources into fresh /tmp binaries. New `inputs.tsv` and `shared.conf` were authored for this comparison. Both clients opened the identical absolute physical paths `/tmp/value-pair/shared.conf` and `/tmp/value-pair/inputs.tsv`. The original broad fixture contains excluded keyed/dotted paths and was NOT rerun. These bounded new rules cover ordinary unkeyed DIRECT VALUES exclusively, not T1471's bare NAME scalar text, keyed direct or dotted text.

Installed reference reports `ModSecurity v3.0.17 (Linux)`, pkg-config 3.0.17, C++17, runtime `/usr/local/lib/libmodsecurity.so.3`. The untouched release tar SHA-256 matches Appendix A (see environment). No native modifications/instrumentation. Local synthetic GET /orchard transactions and ordinary X-Fruit-Stand/X-Fruit-Basket labels only, pass/log rules, no traffic, stress, sensitive labels, collision exploration or security tests.

## Inputs and observations

Ten ordered fresh transactions, shared compiled ruleset: AB, BA, reversed values, three duplicates ABA, same-spelling AA and reversed AA, interleaved one other label, missing, fresh single, unique label. Both request phase1 and response phase3 receive the same header sequence. Match predicates are broad `@rx ^.*$`, fruit-only `@rx ^(?:apple|pear|plum)$`, exact apple and exact pear. Every direct rule stores MATCHED_VAR and MATCHED_VAR_NAME into TX; later TX rules log these values and use exact predicates to expose action effects.

| Input | Native retained fruit-only / saved | Rust request retained / saved | Rust response retained / saved |
|---|---|---|---|
| AB apple, pear | pear / pear | apple / pear | apple / apple |
| BA pear, apple | apple / apple | pear / apple | pear / pear |
| reversed-values pear, apple | apple / apple | pear / apple | pear / pear |
| ABA apple, pear, plum | plum / plum | apple / plum | apple / apple |
| AA apple, pear | pear / pear | apple / pear | apple / apple |
| AA reversed pear, apple | apple / apple | pear / apple | pear / pear |

Names correspond to the actual original spelling of each selected header. AB native `REQUEST_HEADERS:x-Fruit-Stand` versus Rust `REQUEST_HEADERS:X-Fruit-Stand`; response analogous. Native first retained candidate and later saved TX agree in these cases. Rust request's first retained context differs from its later TX effects; Rust response's first retained and saved agree with each other, not native. The ordinary exact apple/pear predicates (including their TX followups and original names) agree across clients for all ten inputs. Missing produces no matches; fresh and unique controls agree. Response processing does not mutate retained phase1 messages.

Interleaved `X-Fruit-Stand=apple; X-Fruit-Basket=banana; x-Fruit-Stand=pear`: broad native retained AND saved banana/Basket. Rust request retains apple/Stand but saves pear/Stand; Rust response retains AND saves apple/Stand. Fruit-only rejects the other group's banana, revealing native retained/saved pear; Rust request retains apple/saves pear; Rust response retains/saves apple. This distinguishes a within-equivalent-key observation from arbitrary cross-group ordering. We do NOT infer general map iteration from the native Basket-first outcome. No global reverse, magic threshold or label-specific production rule is justified. Limit the author fix if broader group order cannot be verified. Preserve selector positions and existing out-of-scope keyed/NAME semantics; this probe does not establish multi-selector-position behavior.

Both clients accept the same rule file: native load 32; Rust load ok. Native stage calls return 1; no interventions at either snapshot (status field default 200, disruptive false). Rust returns Continue for every phase. Logs carry rule IDs, original names, candidate values, saved values and exact followup effects; raw wording is not compared beyond authored msg/logdata. Native host error log callback/audit sinks were not separately captured. No captures/persistence, chains, multi-selector union, exclusions, multi-byte input or other phases claimed.

## Evidence and normalization

`native.raw`/`rust.raw` preserve fresh full outputs; `*.stderr` preserve stderr. `normalized.json` decodes only authored message/logdata hex; no reorder, candidate dropping or value normalization. Phase3 snapshots contain retained phase1 records; these remain, not deduplicated. Version/load and stage return differences are mapped semantically as above, not compared as numeric API equality. `summary.txt` is a bounded request-phase view; normalized JSON contains both phases. `check_observations.py` independently asserts the stated controls/retention/exact predicates and scoped latest-within-label observation; it is not a full compatibility oracle. SHA files bind inputs and clients. Original historical outputs are separate, not counted as new runs.

## Commands / configuration / outcomes

See `commands.sh`, `environment.txt`, build logs and raw outputs. `cargo build -p modsec --locked` on the exact BASE succeeded (dev, cached default profile); g++ source build succeeded; Rust standalone client build succeeded after correcting dependency search paths to this image's `build/*/*/out` layout. Initial conventional debug/deps rustc invocation failed with E0463, retained in `initial-rust-build.log`; corrected build log and command are preserved. Both final clients exit 0. `python3 normalize.py` and `python3 check_observations.py` succeeded. No library test target, Clippy or formatting check was run: no product changes, measurement-only assignment. These are separate statuses, not implied by build success.

`Cargo.lock` unchanged/preserved. `cargo metadata --locked` source/license inventory saved in dependencies.tsv; production package and native source LICENSE are Apache-2.0. Cargo dependencies use the crates.io registry; no new or upgraded dependency. Optional cargo audit initially failed on unsupported --offline, then no-fetch failed because DB absent; these attempts were not evidence of a dependency vulnerability. Subsequently ordinary `cargo audit` fetched the public RustSec DB, scanned 43 dependencies successfully and reported no vulnerabilities; DB commit preserved. No dependency release-age admission is attempted because no versions changed. No cargo deny requirement is imposed. Reference library remains research-only, never linked into the Rust engine.

## §5.5 English gap handoff

Semantic difference, open, discovered on BASE above; scope ordinary unkeyed request/response header direct value predicates and retained original names/TX action effects. Cases AB/BA/ABA/AA and interleaved are permanent-preservation candidates linked to the public #764 rule113 AB issue; not a new independent review. Observable minimum: AB fruit-only native retained pear vs Rust apple in both phases; response saved TX also pear vs apple. Request saved TX already pear, so changing candidate order without preserving action behavior can regress a passing control. Root cause not proven by this measurement; native source/execution and existing Rust evaluation excerpts are included only as context. Author should associate with existing root-cause gap, add regressions and independently confirm on integrated fixed main per FAST §5.1. Do not close based solely on these before-fix results.

## §5.5 中文差距交接

类别为语义差异，状态未关闭，发现版本为上述 BASE；范围仅为无键请求/响应头直接值谓词、保留的原始头名称和后续 TX 动作效果。AB/BA/ABA/AA 及插入另一普通头标签的用例应永久保存，并关联公开 #764 规则113 的 AB 问题；本报告是参与设计方证据，不是独立审查。最小可观察差异：AB 的 fruit-only 谓词两阶段均为官方保留 pear、Rust 保留 apple；响应阶段保存的 TX 也分别为 pear 与 apple。请求阶段 Rust 后续 TX 已为 pear，修改候选顺序不可破坏该已通过控制。实测未证明根因；所附源码片段仅供上下文。作者应关联既有根因差距、加入回归，并按快速阶段 §5.1 在修复集成的固定主线版本独立复验；不得凭本次修复前证据关闭差距。不同键组的无序映射遍历顺序没有得到一般性验证，不能据单次 Basket 优先结果推断全局顺序。
