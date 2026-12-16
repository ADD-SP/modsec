# T1867-LATE-DEFAULT-001

- **类别/状态：** 已确认的加载/行为兼容差异；T-1876 已实现修复，仍待独立原版对照和修复后复核。独立使用未修改的 v3.0.17 验证前不得关闭。
- **原始证据：** 公共 PR #919 评论 7777131240，测量集成 SHA `d74f10d86cf713d8fa66b3653bc6d0c88d6a0fec`；完整对照产物为 `417ffa27-3b2a-4a2e-8708-0bd5bfb35e73`。此处保留报告中的最小输入及结果。
- **最小输入，按物理单元顺序：**

  `00.conf`
  ```apache
  SecRuleEngine On
  SecRule REQUEST_HEADERS:X-Fruit "@streq kiwi" "id:986400,msg:'late'"
  ```

  `01.conf`
  ```apache
  SecDefaultAction "phase:1,pass,log,t:lowercase"
  ```

- **原始配对观察：** 原版 v3.0.17 按物理单元顺序加载返回 `1,0`；请求头值 `KiWi` 匹配后产生阶段 1 的 `986400`/`late` 消息，且无干预。原生合并字节也接受。普通 Rust 分单元及合并编译均在 `00.conf:2` 因“rule requires phase:1 and pass or deny”拒绝；两个组合 API 也拒绝。显式添加本地 phase/pass/log 后不再失败。公共原生输出及来源见上述产物。本记录不声称兼容任意重复 Native RulesSet 加载。
- **参与设计者的原生特征测量：** 确认 #934 已合并后，agent-4477 使用未修改的 3.0.17 公共 C++ API 执行：28 个配置分别采用分单元/合并共 56 个进程、51 个成功规则集和 153 个独立合成事务。仅源文件报告、确切命令、原始最小配置和原始证据均保存在 `native/`；产物 `b10023e1-e3a3-47a1-9c01-600bdf5c2e69`，SHA-256 `eb17d40ad10440d943700200dfd401ef7e61b138a9e4b3fb24ef00398ecadf01`。原始最小例分单元加载返回 `1,0`，合并加载返回 `1`；顺序输入 `KiWi/LyChEe/KiWi` 得到阶段 1 的 `late/none/late`。控制涵盖无默认（原生接受但不匹配 lowercase 规则；Rust 保留无默认时报错，不泛化回退）、phase-2 默认（不转换隐式 phase 1）、显式 phase 2、不匹配、本地 `t:none`、本地 `nolog`、多标签、前后位置、错误及新事务。重复原生加载接受同阶段重复默认，但合并文件拒绝，二者分别记录。这是参与者测量，**不是修复后的独立 Rust 复验**。

- **根因：** 编译器按源顺序加载默认动作。它虽保留了后置默认转换以供前置规则使用，却没有让已实测的 phase-1 普通默认动作补足规则省略的 phase/action 要求。
- **T-1876 实现：** 预扫描保留 phase 默认动作的降低结果，同时保留有序验证流程。普通规则无显式 phase 且没有链父项时，后置 phase-1 默认可提供继承的 pass/log 动作元数据；共享编译器仍按原有规则处理阶段选择及本地动作语义。转换仍使用有效转换阶段。没有增加任意回退、不支持动作或特定规则 ID 逻辑。
- **永久公开回归：** `crates/modsec/tests/late_default.rs` 覆盖合并普通 `Engine::load`、分单元普通 `load_sources`、组合来源、lowercase 后匹配 `KiWi`、`late` 消息、未匹配 `plum`、本地 `t:none`、显式 phase-2 不泄漏以及缺少默认时原有失败。现有组合单元测试覆盖多标签顺序及规则前后的默认声明。原生夹具字节保存在 `native/original-minimal/`。
- **§6.4 范围：** 生产变更位于安全 Rust `crates/modsec/src/compile.rs`；没有新增或修改 unsafe 函数/方法/块/impl、FFI 调用、安全不变量、依赖或可达 unsafe 路径。新增测试和文档同样为安全代码。本变更不直接或间接影响任何 §6.4 对象。
- **作者检查：** 初始 T-1876 检出上的实现前回归失败：合并及分单元组合编译均报 `missing phase and pass or deny`。在检查点 `fd21e21c587bbca90b25a28572e1bd6c72a66a46`，`cargo test -p modsec --test late_default --test implicit_phase_default_transform` 通过（5 + 4 个测试），格式化后 `cargo +nightly fmt --all -- --check` 通过。其他必要命令结果记录在 PR 检查清单。

## 作者验证清单

Rust 实现版本 `a06564d9649abab700845534c56dcac3086eceef` 基于分配的 #934 后检出；以下运行后没有再改动源码或依赖。

- `RUSTFLAGS='-D warnings' cargo build --locked -p modsec`：通过。
- `RUSTFLAGS='-D warnings' cargo test --locked -p modsec --lib`：269 项通过。
- `cargo test --locked -p modsec --test late_default --test implicit_phase_default_transform --test ordinary_transformations --test method_units --test default_action_crs --test default_action_setvar`：所选目标全部通过；包括 5 项 late-default、4 项 #934 隐式阶段、6 项普通转换、22 项方法单元、default-action CRS 用例（2 项因夹具缺失而忽略）及 9 项 setvar。
- `cargo test --locked -p modsec --test phase1`：93 项通过（§2.1 范围）。
- `cargo test --workspace --locked`：通过，含文档测试。因缺少固定 §A 夹具，14 项明确依赖 CRS/上游配置夹具的测试仍被忽略；作者运行保存于 `/tmp/t1876-workspace.log`，具体忽略项见日志。这是范围遗漏，不是失败报告。
- `cargo clippy --workspace --all-targets --locked -- -D warnings`：通过。
- `cargo +nightly fmt --all -- --check`：应用 `cargo +nightly fmt --all` 修正初次格式差异后通过。
- `cargo audit`（cargo-audit 0.23.0；加载 1,651 条 advisories；扫描 Cargo.lock 中 43 个 crate 依赖）：退出码 0，无输出发现。`cargo deny check licenses sources`（cargo-deny 0.22.1）：通过。`Cargo.toml`、crate 清单和 `Cargo.lock` 均未改变；未新增/升级依赖，因此无需新增依赖的发布时长准入检查。

以上均为作者检查，不能替代修复后的独立原生对照/审查。本地任务不声称已运行完整 CRS 套件、覆盖率、随机对照或 Safety Agent 报告。
