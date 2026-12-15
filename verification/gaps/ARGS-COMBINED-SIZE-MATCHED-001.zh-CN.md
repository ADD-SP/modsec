# ARGS_COMBINED_SIZE 匹配值文本：ARGS-COMBINED-SIZE-MATCHED-001

- 状态：已实现定向配对复现和 Rust 修复；更广泛的兼容性 Gap 仍开放。
- 范围：普通 URL 查询参数及 `application/x-www-form-urlencoded` 表单参数、phase 2、`ARGS_COMBINED_SIZE`、`MATCHED_VAR`/`logdata` 和后续精确字符串消费者。仅使用合成输入 `fruit=pear`。未重放 XML 客户端，未改变请求体策略、查询参数来源、集合生命周期/计数、日志查询访问；无外部流量或安全载荷。
- 原始触发证据：公开 issue/comment #706/#7752729540（`646215f`）报告 XML `OnlyArgs` apple 的 logdata 为 `19.000000`，而记录值为 `19`。原记录仍保存在 `verification/gaps/xml-args-stage-fixtures/xml-OnlyArgs.raw.txt`、`xml-OnlyArgs.reproduced.txt`、`xml-OnlyArgs.conf` 和 `xml-OnlyArgs.body`；phase-two 规则 118720 及后续规则 118820/119020 是原始引用。本配对查询/表单客户端没有重放或复制这些 XML 文件。T1335 的 XML/请求体策略/名称元数据工作和 T1331 的日志查询访问工作均相互独立且未更改。

## 配对客户端和观测

两端使用完全相同的 `ARGS-COMBINED-SIZE-MATCHED-001.conf` 规则，客户端分别为 `ARGS-COMBINED-SIZE-MATCHED-001-native.cpp` 和 `crates/modsec/tests/setvar_argument_macros.rs::combined_size_matched_macro_text_reaches_phase_two_consumers`。两端各运行五个独立新事务：无参数 `/fruit`、空查询 `/fruit?`、存在但名称/值为空的 `/fruit?=`、查询 `/fruit?fruit=pear`（空 body）和普通表单 `/fruit`（body `fruit=pear`）。使用 POST、HTTP/1.1、URL 编码 content type、content length、请求头阶段、请求体 append（包括空 body append）及显式请求体/phase-two 处理。Rust 客户端也显式执行请求头和请求体阶段。没有用 query-plus-form 混合用例替代这些来源控制。

未修改的 v3.0.17 加载共享配置 11 条规则；所有用例的 URI、headers、body append、body phase 均返回 1。无参数和空查询的消息为 `933600,933605`，marker data 是 `size=`，numeric-zero 的 MATCHED_VAR 为空；两种精确零文本都不匹配。存在的 `?=` 参数得到 `933600,933605,933611`，data 为 `size=0.000000`，数值/精确固定文本均为 `0.000000`，而精确整数规则 933612 不匹配。查询和普通表单 `fruit=pear` 的消息顺序为 `933600,933601,933602,933603,933606,933607`。原生公开 `m_rulesMessages` 中 phase marker 933600 的 data 字节是 ASCII `size=9.000000`；正值目标、后续数值消费者、后续 TX 精确文本消费者、数值 `@eq 9` 及直接精确文本消费者的 data 均为 ASCII `9.000000`（十六进制 `392e303030303030`）。精确 `@streq 9` 消费者 933604、933608 不触发。修复后的 Rust API `messages()` 具有相同的逐用例消息 ID 顺序和精确 logdata；永久测试断言全部五个用例。

同一规则/输入下，修复前 Rust 运行得到 `933608`（直接 `@streq 9`），而没有 `933607`（直接 `@streq 9.000000`），尽管 `MATCHED_VAR` 日志为 `9.000000`；TX 保存的宏值本身也是 `9.000000`。这证明差异影响实际后续规则匹配，而非仅仅日志格式不同。先前只在宏展开时投影了公开 MATCHED_VAR 文本，直接字符串比较仍收到整数文本。修复仅在规则变换/比较前，把非空且全部为 ASCII 数字的 `ARGS_COMBINED_SIZE` 候选字节投影为实测的 `.000000` 文本。不会改变源值、尺寸算术、数值运算符语义、其他数值变量或空/缺失值。已有数值 `@eq 9` 和非零宏赋值回归继续通过。精确文本通过独立字符串比较确认，而非从数值相等推断。

零/缺失控制也在配对公共配置中：无参数/空查询仍为空文本且匹配数值 `@eq 0`；URI `?=` 零字节参数文本为 `0.000000`，匹配精确固定文本而不匹配精确整数文本。既有 Rust 测试 `combined_size_zero_assignment_has_a_framed_public_value_and_later_control` 另行断言由宿主提供的空名称/空值参数宏赋值仍为 `Some(empty)`，而非缺失或 ASCII 零，且不匹配 `@streq 0`；该行为保持不变，因为配对原生证据针对的是已解析 URI 查询，不是这种宿主输入表示。数值零匹配不意味着空标量文本有任何特定字面值。未新增或重写 typed numeric getter；配对公共配置明确覆盖数值 `@eq`。

## 复现与来源

在本地安装 ModSecurity v3.0.17 的仓库根目录执行原生客户端：

```sh
g++ -std=c++17 -Wall -Wextra -Werror verification/gaps/ARGS-COMBINED-SIZE-MATCHED-001-native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/args-combined-native
/tmp/args-combined-native "$PWD/verification/gaps/ARGS-COMBINED-SIZE-MATCHED-001.conf"
```

Rust 配对客户端：

```sh
cargo test -p modsec --test setvar_argument_macros combined_size_matched_macro_text_reaches_phase_two_consumers --locked -- --nocapture
```

原始输出分别为 `ARGS-COMBINED-SIZE-MATCHED-001-native.raw.txt`（原生公开消息字节以十六进制记录）和 `ARGS-COMBINED-SIZE-MATCHED-001-rust.raw.txt`（Rust 公开规则消息及 logdata）。原生来源：`pkg-config --modversion modsecurity` 为 `3.0.17`；运行时为 `ModSecurity v3.0.17 (Linux)`；官方源码包 SHA-256 为 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`；G++ 14.2.0；Debian 13.8。没有修改或插桩参照源码。原生客户端的服务器日志回调警告单独写到 stderr；测量依据是公开 `m_rulesMessages`。没有更改依赖。

共享规则配置与两个独立实现的客户端构成最小配对证据；此前 setvar-RHS 探针并不能证明匹配目标文本行为。旧失败实验没有保存可恢复的二进制或原始输出，无法还原；本次新建的精确字符串判别用例予以替代。原生设计测量是参与设计者证据，不是独立验证，也不代表 §5.5 Gap 已关闭。有限 ASCII 查询/表单配对尚未覆盖百分号编码、任意数值变量、除 `t:none` 外的变换、空/缺失配对、大尺寸、其他处理器、XML/JSON、响应/日志阶段或所有 typed getter API。独立验证和更广范围完成前，原 Gap 保持开放。
