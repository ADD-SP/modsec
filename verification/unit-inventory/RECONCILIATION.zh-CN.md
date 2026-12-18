# 固定版本 UNIT 逐次用例核对（T-2844）

引擎及执行适配器固定于 `f0f4cdafcf2447e3d4be0454cd8eaad6e0a6c284`。
仅新增验证工具、测试、文档和证据；未修改原始输入、预期、生产引擎、依赖或锁文件。
[English](RECONCILIATION.md)。

## 复现

```sh
bash verification/unit-inventory/reproduce_reconciliation.sh /tmp/unit-accounting
python3 verification/unit-inventory/reconcile.py \
  --operators /tmp/unit-accounting/operators \
  --transformations /tmp/unit-accounting/transformations \
  --output /tmp/unit-accounting/accounting
```

已有执行器保留归档比对、源码快照、运行版本、链接信息、编译配置及允许的环境变量、
原始请求和进程字节。全部本地离线，无插桩。核对器不执行用例，而是重新绑定原始摘要及
序号、重建请求、解析保留的标准输出、重算断言及实际行为比较。重复或孤立身份、
原始用例变更、请求替换和伪造观测均拒绝；缺失记录仍保留且不可比较。
测试还覆盖双方断言同时失败、快照隔离、未定义转换不得派发。
产生证据的检出及当前引擎/适配器必须与固定版本一致；允许仅验证代码变化的后继提交。

## 本次实测

| 类别 | 原始次数 | 实际一致 | 配对保留 | 官方断言通过/失败/保留 | Rust 断言通过/失败/保留 |
|---|---:|---:|---:|---:|---:|
| 操作符 | 3955 | 3939 | 16 | 3943/0/12 | 3939/0/16 |
| 转换 | 381 | 380 | 1 | 369/11/1 | 369/11/1 |

逐例账本有 4336 行，保留原始 JSON、文件摘要、原始序号、注册状态、实际值与原始断言。
摘要在 `evidence/T2844/summary.json`，完整原始证据及账本随 PR 归档。
`residuals.json` 保存 28 个非通过/保留位置及历史 Base64 原例（共 29 行）。
25 个操作符 `re_groups` 字段未被原版解析或断言；转换 `ret` 也未被原版断言。
因此 380 个转换实际一致包含 11 个原始输出断言失败，绝非 380 个通过。

剩余位置与分类：

* `operators/geoLookup.json#1`：官方初始化并返回假；Rust 拒绝非空 `TestCase` 操作数。
  属于公开桥接加载限制，不能删除操作数。原始事务没有配置数据库。
* `operators/validateByteRange.json#1,#2,#3`：官方初始化失败后仍求值；Rust 构造器拒绝，
  没有失败后的对象，不能编造 Rust 布尔结果。
* `operators/detectSQLi.json#0–2`、`detectXSS.json#0–2` 及 `rx.json`、
  `rxGlobal.json` 的 `8,11,12`：12 项安全语言范围排除，两端均未执行，不计通过或完成。
* `transformations/escapeSeqDecode.json#5`：原始输入与预期的 `\\xga` 转换都使 `%3x`
  未赋值，随后读取未初始化的 `p`。属官方工具缺陷；不执行、不选任意字节，实际值及比较为空。
* `transformations/phpArgsNames.json#2–12`：两端工厂通用回退均保留输入；11 个原始输出断言
  都失败。单列官方预期偏离，不计引擎差异或通过。
* `transformations/base64Decode.json#5`：本次两端原始输出均为 `5465737443617365`，
  原始断言通过。全部六个 base64Decode 原例一致；历史 NUL 差异在此固定版本已不存在。
  不据此关闭更广 Base64 Gap 或替代独立复验。T-2837 负责其他 Base64 能力，此处不重复生产修改。

`harness-source-audit.json` 保留与发布归档一致的加载器、断言、工厂原文及摘要。
原版资源缺失分支设置跳过标志后未返回，仍继续派发；资源字段不证明未注册或未执行。
此处没有声称执行原版完整 harness。

## 注册及历史总数仍未解决

4336 是全部 64 个文件的原始来源分母，不是官方注册实测数。历史 4329 没有逐次注册凭据。
差值七不能指认七个遗漏位置；所有注册状态均为 `unknown_no_original_harness_receipt`。
源码加载器遍历数组并追加，但同时调用已知不确定的转换；运行它不能提供可靠确定性证据。
`countall` 只是选项，不是安全的只发现路径。不得由源码或组件结果伪造注册凭据。
完整可靠的官方逐次注册凭据、保留能力和范围排除仍是阻塞，未达到 §2.2/§5.2 完整执行。
历史 4329 不得替代来源分母。

## 检查及变更范围

已有复现脚本通过锁定离线构建、41 个受影响 Rust 测试、Python 回归、真实配对 KAT、
协议故障控制、全目标 Clippy `-D warnings` 及 nightly fmt。
新增代码仅 Python 和 shell；核对时回调只提供已捕获进程字节，且仅执行已有本地资源认证。
没有新增或影响项目自写 unsafe 函数/块/impl、FFI、契约或不变量。
不声称更广的阶段/日志/状态兼容性，也不替代独立结论。

## T-2890 后续（不关闭 Gap）

[选择映射与普通用例实际凭据](SELECTION.zh-CN.md) 不运行转换即可证明全部 4336 个
来源位置的原版结构选择，并保存 13 项 phpArgsNames 原版运行器执行凭据。十一项共同
期望失败均有原版运行器和两端公开客户端实测。历史 4329 的身份映射仍无证明。
修正此前过强的前提：§5.2 允许忠实适配器；缺少原版运行器凭据或内部回调本身不要求
插桩，也不单独阻止适配结果计数。真实保留或不可靠的结果仍未完成。
