# Argument-name match identity (T-2191)

The regression and paired measurements are retained in [`verification/argument-name-field-identity/t2191-pairs/README.md`](../verification/argument-name-field-identity/t2191-pairs/README.md), together with source clients, shared physical rule/input files, raw ordered observations, normalized records, environment/version records, checksums, and reproduction commands. The participating Designer measured the initial workspace base (`9a624f131735533602e60ee528c828c48e6fbc0a`) and the exact post-fix checkpoint (`a15928e75d5b7f06b2380602e0db68aa63f142c0`). This is author-support evidence, not an independent verification.

On the public PR #1061 counterexample, six cumulative match observations were collected for each implementation before the fix. Three field-name observations differed: Rust omitted the actual key in `MATCHED_VAR_NAME` for bare `ARGS_GET_NAMES` / `ARGS_POST_NAMES`; native v3.0.17 reported `ARGS_GET_NAMES:guava` / `ARGS_POST_NAMES:guava`. The literal selector control and negative input agreed. The finite altered fruit-label fixture adds combined `ARGS_NAMES`, missing filters, repeats, fresh names/transactions and empty/absent sources. Before the fix, 12 of 62 observations differed in bare GET/POST name attribution; afterward all 62 records agreed in order and content. Public fixture results likewise agreed after the fix (6 records). These observations do not establish universal compatibility. Rust typed host projections are separately asserted; host explicit-source multiplicity has no native pairing claim.

The scoped production change associates matched field-name identity on the existing effective candidate path. It does not alter source ordering, counts, bytes, selector families, scheduling, headers, or bridge ordering. The change introduces no new FFI or `unsafe`; no §6.4 objects are affected by the patch. The paired verification compiles clients against public APIs and the installed, unmodified v3.0.17 source/library; no production libmodsecurity dependency is added.

## 中文说明

回归测试及配对测量见 [`verification/argument-name-field-identity/t2191-pairs/README.md`](../verification/argument-name-field-identity/t2191-pairs/README.md)，其中保存了源代码客户端、双方共用的物理规则和输入文件、原始有序观测、规范化记录、环境/版本、校验和及复现命令。参与设计的成员测量了初始基线 `9a624f131735533602e60ee528c828c48e6fbc0a` 和修复后的精确检查点 `a15928e75d5b7f06b2380602e0db68aa63f142c0`。这是作者辅助证据，不是独立验证。

针对公开 PR #1061 的反例，修复前双方各有六条累计匹配观测，其中三条字段名观测不同：Rust 的裸 `ARGS_GET_NAMES` / `ARGS_POST_NAMES` 在 `MATCHED_VAR_NAME` 中遗漏实际键；原版 v3.0.17 返回 `ARGS_GET_NAMES:guava` / `ARGS_POST_NAMES:guava`。字面量选择器控制和负向输入一致。有限的水果标签变体覆盖组合 `ARGS_NAMES`、缺失过滤器、重复、全新名称/事务以及空/缺失来源。修复前 62 条观测中有 12 条裸 GET/POST 归属不同；修复后 62 条记录顺序及内容全部一致。公开夹具修复后六条记录也一致。这些观测不证明普遍兼容。Rust 类型化宿主读取另行断言；宿主显式来源的多重性没有原版配对结论。

生产修改通过现有有效候选路径关联匹配字段名，不改变来源顺序、计数、字节、选择器族、调度、请求头或桥接顺序。修改未新增 FFI 或 `unsafe`，无受影响的 §6.4 对象。配对验证通过公开 API 编译客户端，并使用已安装且未经修改的 v3.0.17 源码/库；生产引擎未增加对 libmodsecurity 的依赖。
