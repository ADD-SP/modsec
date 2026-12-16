# T-1427 作者侧修复前公开接口对照

实测产品版本为任务 workspace.base `5cbed6d56cc6c6214e7654511ae556af2dfcb789`，并非移动默认主线、PR 评审版本或旧 dc4aeca 提交。参与设计者 agent-3435 亲自编译并运行 C++17 与 Rust 两端，不属于独立复验。无产品修改、依赖变动、插桩、测试流量或安全测试。

## 发现与未关闭差距

#742 评论 7755442829 所述第一阶段直接零值差异复现，但“缺失”推断不准确：原版标量**存在且为空**。其数量为1，并且直接等于空字符串的谓词匹配；Rust 此时直接等于0。两端保留宏均为空。修复应保持数量，仅调整实测的发布前直接值，不能删除该标量。

original.conf 按公开评论重建原始请求、限制与阶段契约，并增加空值、数量、处理器和诊断探针；不宣称与旧夹具逐字节一致：旧证据 artifact 522397f3-5fce-4cf3-aabd-65b239e1a9c3 对本任务不可用。minimal.conf 保持相同配置、生命周期和输入矩阵，仅保留 JSON 选择、保留快照及第一阶段三个直接比较。每个夹具两端读取**同一物理文件**与 cases.tsv 同一顺序输入。每个夹具共用规则集、创建五个全新事务，正文无换行。

- 第一阶段五例：原版 body 直接空、数量1、保留空；Rust body 直接0、数量1、保留空。processor 两端均直接空、数量1、保留空。
- 第二/五阶段：fig15、pear16、fresh_fig15、berry15 的 body/processor 均直接0且保留0，数量1。
- grape17 第二/五阶段：body 直接1且保留1；processor 直接空且保留空；各数量1。两端相同。
- 其余有序保留消息完全一致。selected 始终 JSON；诊断仅 grape 第二/五阶段为 `Request body excluding files is bigger than the maximum expected.`。
- 原版两个夹具共70次宿主调用均返回1、无干预、状态200、无暂停/URL/log；Rust 请求头、正文、日志均 Ok(Continue)，附加正文 Ok(())。Rust 以构造接口提供 URI/请求头，不暴露原版对应返回码。无连接、响应阶段调用。

## 空值辨别及初次失败

原版拒绝字面 `"@streq "` 语法，发生在加载时；失败夹具和原始错误保留于 initial-empty-operand-rejected/。最终使用直接 `REQBODY_ERROR "@streq %{TX.t1427_absent}"`，processor 同理。TX.t1427_absent 从未赋值，目标展开为空。这是普通公开规则宏，不是插桩。原版空值比较匹配且数量1，证明存在空值，而非缺失。两端 processor 空值比较也验证同一辨别器。永久回归应采用最终有效形式。

## 复现与证据

将归档还原至 /tmp/t1427，在指定提交执行：

```sh
cp /tmp/t1427/client.rs crates/modsec/examples/t1427_author.rs
bash /tmp/t1427/run.sh
python3 /tmp/t1427/compare.py
```

run.sh 保存 g++ C++17/pkg-config 及两次 cargo run --locked -p modsec --example t1427_author 的确切命令，无离线解析或测试过滤。最终四次客户端运行均成功。随后仅显示日志的 tail 命令失败，不影响先前成功步骤。compare.py 验证两个夹具共10个事务的完整有序消息、宿主结果和预期差异；其通过表示成功识别修复前差距，不是兼容通过。normalized.json 为语义提取，原始输出未改写。

初始 artifact 26c3951e-925c-4b69-9874-22ce7b77e570 在编译前保存两个客户端及初次无效空操作数。更新 artifact 5286ab8e-3052-4adb-87b5-88c18855e4ab 保存最终空宏版本。最终归档含两端源码、生成器、配置、输入、顺序、命令、编译日志、原始结果、对照脚本、环境、哈希和中英文报告。无需保留二进制，可本地重建。临时 Rust example 在存证后删除，作者可复制源码复用。

## 环境、来源及公告

environment.txt 与 license-sources.txt 保存 Rust/Cargo/C++ 版本、标志、内核、相关环境变量、pkg-config、动态链接对象、上游压缩包及 Cargo.lock 哈希。运行时与 pkg-config 均为未修改的本地3.0.17，来源 /opt/modsecurity-3.0.17，许可证 Apache2.0；保存工作区清单许可证/来源。无新增 Rust 依赖或锁变化，因此无新增版本年龄准入事项。

仅只读访问上游公开公告元数据第一页：`curl --max-time 25 -fsSL 'https://api.github.com/repos/owasp-modsecurity/ModSecurity/security-advisories?per_page=10'`，原始结果保留；不作穷尽保证，无公告复现或测试。未运行、也不要求 cargo audit/deny。以版本、头文件、哈希核验来源，未独立重建原版。

## 局限与交接

仅五个确定性本地良性事务、原始契约及缩减夹具；不覆盖语料、XML、多段、解析失败、总限制变体、审计输出或完整兼容。未运行或声称工作区测试、干净构建、Clippy、格式检查；这里仅有实际公开客户端编译运行和结果比较。作者须分别记录构建/测试/Clippy/格式命令、版本、配置、范围和结果，复用不受影响的有效检查。保护 #742/#736 后续阶段回归，仅调整被本次配对结果推翻的断言。将原始契约、最小夹具和双语证据永久保存在 §5.5 差距/回归中；独立修复版复验前不关闭。本作者侧证据不能替代独立评审。

## 实现后续

依据实测的直接变量生命周期已在 Rust 事务解析器中实现：正文检查前，`REQBODY_ERROR` 解析为存在但字节为空的标量；事务状态记录正文检查后才返回 `0`/`1`。保留宏展开仍在检查前为空。处理器错误、诊断信息、宿主结果及正文处理后的可见性均未改变。永久回归测试：`crates/modsec/tests/request_fields.rs` 中的 `reqbody_error_direct_scalar_is_present_empty_before_body_inspection`，断言空目标匹配且提前的直接零值不匹配。本目录保留原始与最小配对公开夹具、客户端、命令、原始输出和哈希。独立固定版本的原生复验仍待完成；这是开放的 §5.5 差距，不能视为兼容性问题已关闭。

基于 `5cbed6d56cc6c6214e7654511ae556af2dfcb789` 的工作区检查：`cargo test -p modsec --test request_fields --locked` 通过（90项）；`cargo clippy -p modsec --all-targets --locked -- -D warnings` 通过；`cargo +nightly fmt --all -- --check` 通过。各项分别记录；不代表已完成干净环境构建。

## 区分两种 retained 可观察值（审查后续）

原始请求指的是带字面分隔符的**标量展开**，例如 `body=[%{REQBODY_ERROR}];proc=[%{REQBODY_PROCESSOR_ERROR}]`。现有 Rust 回归对五个用例在 phase 1、2、5 逐一断言完整字符串：phase 1 为 `body=[];proc=[];selected=[JSON]`；三个未超限用例在 phase 2/5 精确为 `body=[0];proc=[0];selected=[JSON]`；17 字节用例精确为 `body=[1];proc=[];selected=[JSON]`。这是 #742 要求的原始可观察值，不使用 count macro。

另行处理 Reviewer 评论 #6363417074 提出的新写法 `%{&REQBODY_ERROR}`。极小的公开 SecLang 探针及两端输出保存在 `delimited-flag-probe.conf` 等文件中。已安装的原生 v3.0.17 在加载时拒绝该规则（原始诊断为 “Expecting a variable, got: &REQBODY_ERROR”）。Rust 接受规则，但执行 `process_request_headers()` 时明确返回 `InvalidMacro("&REQBODY_ERROR")`，并未产生展开/读回值。Rust KAT `delimited_flag_reference_macro_expansion_is_not_the_scalar_readback` 固定此行为；原生对照可用保留的公开 C++17 客户端和配置重现。因此两端均不支持将 `%{&...}` 作为 retained expansion，但失败阶段不同。它与原始证据中受支持的 SecRule selector `&REQBODY_ERROR`（基数）不同。本记录仅说明可用性/行为，不更改 macro 策略，也不声称两端一致。

以上分别回应连续审查意见 #6363291751、#6363340467、#6363417074；最新提出的表达式问题作为独立探针记录，未与原始带分隔符标量读回要求混为一谈。

## 保留元数据文本中的计数选择器（引擎后续修复）

保留的 `delimited-flag-probe.conf` 是 `%{&REQBODY_ERROR}` 与 `%{&REQBODY_PROCESSOR_ERROR}` 出现在 `logdata` 时的公开双端复现：未修改的已安装 v3.0.17 C++17 客户端在加载阶段拒绝规则（`Expecting a variable`）；修复前 Rust 客户端则加载成功，并在请求头处理时以 `InvalidMacro` 失败。Rust 现于保留 `msg`/`logdata` 文本的准入阶段拒绝计数选择器语法，使错误阶段与原生一致。同一验证也涵盖兄弟计数元数据引用 `%{&ARGS}`。这不改变受支持的直接选择器形式（`SecRule &ARGS ...`）、标量引用或普通字面文本。永久回归测试为 `crates/modsec/tests/duration_text_admission.rs::count_references_fail_at_load_only_in_retained_text`。修复前双端原始输出和源文件保持不变；该修复不关闭原有直接标量生命周期差距。

兄弟计数探针 `count-sibling.conf` 在 `msg` 中使用 `%{&ARGS}`；同一已安装公开 C++17 客户端在加载时返回 `Expecting a variable`（原始结果见 `count-sibling.native.out`/`.err`）。
