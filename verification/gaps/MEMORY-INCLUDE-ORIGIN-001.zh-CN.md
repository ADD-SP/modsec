# MEMORY-INCLUDE-ORIGIN-001

- **类别/状态：** 功能缺失 / 本地已实现；第一阶段有限的仅加载对照。独立 PR 审查待完成。
- **初始观察：** #787 公开评论 6363935824 与 #776 审查 6363706944 指出：包含普通 `Include` 的内存根配置缺少来源身份，`Engine::load` 无法像 `Engine::load_file` 一样定位同一子文件。原有纯字符串 `Engine::load` 保持不变，不增加文件系统访问。
- **改动：** `Engine::load_with_source_and_includes(text, identity)` 显式启用本地 Include 展开。`identity` 只用于诊断和相对路径基准，不会被打开或写入。子文件经现有文件展开和编译流程处理。保留根/子顺序、子文件来源错误及普通缺失文件错误。不声明支持 CWD 回退、通配符、网络、特殊路径或权限行为。
- **合成输入/来源：** 参与设计者 artifact `a25caaef-3b51-45d4-8235-744c05d19cf1`，SHA-256 `9948a679308ed9e051533f213ec2bc9a500d469fdffced6d04bf214f8992de4c`。提取后的相同物理 UTF-8 夹具已提交于 `crates/modsec/tests/fixtures/memory_include/`，含普通果实标签签名（`apple`、`pear`、`plum`、嵌套 `peach`、替代 `mango`）、普通带引号相对 Include 和 pass/log/setvar 标签规则。LF 和 CRLF 文件按原字节保留。
- **原生参照：** 参与者报告其在未修改的 ModSecurity v3.0.17 上，通过公共 `RulesSet::load(text, identity)`、`loadFromUri` 和空 `/tmp/t1506-native-origin/cwd` 下的 `load(text)` 测量。artifact 报告保留输入、客户端、环境、来源哈希和原始输出。参与者命令 `reproduce.sh` 使用 `-Wall -Wextra` 构建小型 C++17 公共 API 客户端并运行 13 项本地用例。LF/CRLF 内存与文件加载均接受 3 条规则，嵌套接受 4 条；规则 ID 顺序分别为 150601/150602/150603 与 150601/150604/150602/150603。有效公共组件声明顺序相同，包含实际观察到的尾部引号。子配置语法错误在 child 第 2 行第 22 列拒绝；普通缺失子文件在 parent Include 第 4 行第 20 列拒绝。空选定 CWD 下无来源内存加载失败。同一 LF 字节配替代身份选择 `mango`；配错误身份定位该子文件。这些是参与者测量，不是独立复验。
- **Rust 复现：** PR 测试修订执行 `cargo test -p modsec --test memory_include --locked`。`shared_native_physical_fixtures_match_order_and_caller_selected_location` 读取相同已提交物理文件，对比 `Engine::load_with_source_and_includes` 与 `Engine::load_file`，断言有效声明顺序、事务规则 ID 顺序、调用方选定的替代子文件及子文件错误来源。其他测试覆盖普通缺失子文件、原有无来源 `Engine::load` 仍报错，以及内存根身份路径不落盘。结果 4 passed。此命令属于 Rust 自测，并非独立兼容性复验。
- **边界：** 仅覆盖上述普通相对 Include。未证明完整 Include 语法、绝对路径、循环、更广文件系统行为或超出列明合成规则序列的事务兼容性。参与者报告原生存在 CWD 候选行为但未测碰撞；此实现刻意不引入环境 CWD 回退。无插桩或生产依赖变更。
