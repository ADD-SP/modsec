# T-1743: included terminal label endings / 包含文件末尾标签换行

## English

- **Category/status:** semantic difference; incremental Rust correction implemented locally; remains open pending independent native verification and residual fixes.
- **Scope:** physical terminal continued `msg:'bilberry-7!"` in a child file loaded by `Include`. The native v3.0.17 observation is that the effective label bytes contain the child's physical ending followed by each enclosing Include directive's physical ending, inner to outer.
- **Fix in this PR:** when the child ends at EOF, preserve a valid physical parent Include line ending. The Rust regression covers parent EOF/LF/CRLF, downstream hit/miss behavior, and rejection of an invalid child suffix. It does not generalize to all nested endings.
- **Paired evidence:** `evidence/T1743-terminal-include-paired/README.md` and `README.zh.md` describe the participating Designer's author-side source-only measurements (not independent review). Evidence records exact input bytes, source, commands, outputs, provenance and limitations. Native results were reused from the cited source archive; no claim of independent native rerun is made.
- **Measured residuals:** 72 accepted groups; before, 36 labels matched native; after, 42. Thirty after-revision groups still differ. For example, child LF + parent LF yields two LF bytes natively but one in Rust; nested EOF child/middle with root LF still omits the root LF. See the TSV/JSON raw comparison. A historical Rust assertion that expected no suffix for child EOF + parent LF is preserved verbatim; its before-pass/after-fail contradicts native and is documented rather than hidden or weakened.
- **Preserved behavior:** complete quoted controls, direct-file and memory-without-Include controls, source locations, typed unsupported-action errors, ordered label/TX observations and fresh-transaction controls are separately recorded. No diagnostic column/range is claimed where Rust reports none.
- **Not covered:** arbitrary paths/loaders, ordinary spaces, memory Include, following declarations, unrelated suffix/text cases, or other errors. No production path expansion or silent skipping is introduced.
- **Follow-up root cause and regression:** the earlier recovery appended the nearest enclosing Include's physical ending only when the child suffix was empty. The native-observed terminal projection accumulates physical endings, so a child LF followed by a parent LF must retain both LF bytes. Source-origin records already identify terminal and empty Include records; the implementation now appends enclosing endings in inner-to-outer order without trimming. `crates/modsec/tests/final_unterminated_continued_action.rs::included_terminal_label_accumulates_child_and_parent_endings` preserves the exact public `elderberry-42!` continued-label reproduction (ID 98103 substituted only for unique permanent regression identity) and a 3×3 child/parent EOF/LF/CRLF matrix, with ordinary PUT hit / POST miss readbacks. This is author-side Rust evidence only; native comparison and broader controls remain pending, and the gap stays open.
- **§6.4:** this is safe Rust only; no unsafe/FFI object is directly changed. Since the corrected bytes flow to observable labels and observers, this statement is not a substitute for independent safety scoping if the final production diff reaches an existing unsafe boundary. No safety evidence is claimed here.

## 中文

- **类别/状态：** 语义差异；已实现增量 Rust 修正，仍待独立原版验证及其余差异修复。
- **范围：** 子文件经 `Include` 加载，文件末尾为续行 `msg:'bilberry-7!"`。原版 v3.0.17 的实测有效标签字节包含子文件的物理结尾，以及每层外部 Include 指令的物理行结尾，顺序由内向外。
- **本 PR 修复：** 子文件在 EOF 结束时，保留有效的父级 Include 物理行结尾。Rust 回归覆盖父级 EOF/LF/CRLF、后续规则命中/未命中及非法子文件后缀拒绝；并未涵盖所有嵌套结尾组合。
- **配对证据：** `evidence/T1743-terminal-include-paired/README.md` 与 `README.zh.md` 记录参与设计成员提供的作者侧源码证据（不是独立审查）。证据保存精确输入字节、源码、命令、输出、来源和局限。原版结果复用所引用的源码包；不声称独立重跑了原版。
- **实测剩余差异：** 72 组被接受输入；修复前 36 组标签与原版一致，修复后 42 组一致，仍有 30 组不同。例如子文件 LF + 父级 LF 时，原版产生两个 LF 字节而 Rust 只有一个；嵌套子文件/中间文件 EOF、根 Include 为 LF 时，Rust 仍缺少根级 LF。详见原始 TSV/JSON 对照。保留了历史断言“子文件 EOF + 父级 LF 不追加后缀”；该断言修复前通过、修复后失败，与原版结果矛盾，已如实记录，未隐藏或弱化。
- **保留行为：** 分别记录完整引号控制组、直接文件与无 Include 的内存控制组、源码位置、强类型 unsupported-action 错误、有序标签/TX 观测及新事务控制。Rust 未返回诊断列/范围时不作此类声称。
- **未覆盖范围：** 任意路径/加载器、普通空格、内存 Include、后续声明、无关后缀/文本及其他错误。本修复不扩大生产路径能力，也不静默跳过输入。
- **后续根因与回归：** 先前逻辑仅在子文件后缀为空时追加最近一层 Include 的物理结尾。原版观察到的终端投影会累积物理结尾，因此子文件 LF 加父文件 LF 必须保留两个 LF。现有来源记录可识别终端行和空 Include 记录；实现现按由内向外顺序追加父级结尾，不裁剪字节。`crates/modsec/tests/final_unterminated_continued_action.rs::included_terminal_label_accumulates_child_and_parent_endings` 固化公开 `elderberry-42!` 续行样例（仅将 ID 98103 替换为永久回归的唯一 ID）及子/父 EOF、LF、CRLF 的 3×3 矩阵，并以普通 PUT 命中/POST 未命中读回。该证据仅为作者 Rust 自测；原版对照及更广控制仍待完成，Gap 保持开放。
- **§6.4：** 本次仅改安全 Rust；没有直接修改 unsafe/FFI 对象。修复字节会流入可观察标签和 observer，因此若最终生产差异触及既有 unsafe 边界，仍须独立界定安全审查范围。本记录不构成安全证据。
