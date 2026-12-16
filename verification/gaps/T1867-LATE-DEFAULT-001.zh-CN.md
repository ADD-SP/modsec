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
