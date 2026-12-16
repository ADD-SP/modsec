# T-1869 / PR #937 参与设计成员成对实测

这是作者侧证据，不是独立验证、审查、安全结论或合并决定。未编辑仓库文件。仅使用新生成的本地良性水果标签夹具；无网络流量、外部 Include、真实规则集、插桩、攻击、漏洞研究或破坏动作。

## 复现

在已发布 PR 的干净检出（本次测试为 `db1dc699de815a0e2ab85e10cf63a23e8b1a055e`）中执行 `bash verification/evidence/t1869-paired/commands.sh`。脚本按自身位置定位证据，并校验检出 SHA、生产源文件 SHA-256，且要求记录的任务基线提交可用。脚本使用私有 `mktemp` 临时构建目录，退出时清理；无需固定 `/tmp` 路径、解压归档、网络或修改检出。需要离线 Cargo 依赖缓存及已安装参考开发库。生成夹具和保留的文本结果仅写入本证据目录。

精确最小输入为 `fixtures/exact-harmless-lf/root.conf`：`Include empty.conf\r\nInclude terminal.conf\n`；empty.conf 为 `# harmless comment\r\n`；terminal.conf 为 `SecRuleEngine On\nSecRule REQUEST_METHOD \\\n  "@streq GET" "id:76212,phase:1,pass,log,msg:'feijoa-95!"`，双引号后立即 EOF。`exact-harmless-crlf` 仅将续行结尾改为 CRLF；另保留 ordinary-comment 一对。manifest.json 保存全部物理字节 hex、哈希、输入路径、命中方法；src/generate.py 可精确重建。Include 均为夹具内相对路径。

命令：`<native> <evidence-dir>/fixtures/exact-harmless-lf/root.conf GET`；Rust 使用 `<build-dir>/after/target/debug/examples/ancestry_evidence` 加同一路径与 GET，before 替换 after 即基线。其他用例的路径与方法见 manifest（多数 PUT）。每配置三次全新事务：命中、POST 未命中、再次命中，URI `/orchard`，仅请求头阶段。原版 processURI 参数顺序为 URI、方法、版本。动作仅 pass/log 和良性 TX 赋值。

## 版本与检查

Rust before 为任务真实基线 `68004842b952cd1e899bf5acdd670fe30ef3293b`，after 为检出中已提交的生产源代码；记录测量 head `e5d5f7646585fd05264f712f79c1e8055876fc10` 与复跑检出 `db1dc699de815a0e2ab85e10cf63a23e8b1a055e` 的生产 `lib.rs` 字节一致，SHA-256 为 `9ff6adf6b10809c35759356b17b7cc8c170ff6b39aa0caba0b7a00154de8eb11`。未声称运行历史 c99a0014、49b00c41、167db8bb。原版未经修改，pkg-config 与运行时 whoAmI 确认 v3.0.17；附录 A 源码包 SHA-256 为 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`，实测一致。environment.txt 仅含允许的编译器、链接及可选组件信息，无完整环境转储。

两个 Cargo.lock 相同并已保存，无依赖新增或升级。工作区及原版许可证均为 Apache-2.0。已读取本地原版 v3.0.17 CHANGES 中公开 GHSA 修复摘要，见 local-source-license-advisories.txt。未联网刷新公告，未运行可选 cargo audit/deny，不声称全面公告检查无问题。

两个 `cargo build ... -p modsec --example ancestry_evidence --locked --offline` 及 C++17 pkg-config 编译均成功，原始构建输出保存。未运行或声称 cargo test/workspace、Clippy、fmt，也未运行官方单元/回归/CRS 测试。

## 实测结果

60 个配置：双方均接受 58 个、拒绝 2 个；每客户端 174 个全新事务，共 522 个。原版 URI/请求头返回均为 1，Rust 均为 Ok(Continue)。基线 44/60 配置与原版一致，修复版 60/60 在记录观察项一致。summary.tsv、comparison.json、raw 保存逐条原始结果；validate.py 另核对加载、退出、阶段成功和修复版一致性。

四个精确最小夹具均复现回归。exact-harmless-lf 中原版规则 76212 消息 hex 为 `6665696a6f612d393521220a`（feijoa-95! + 双引号 + LF），基线多加 CRLF（末尾 220a0d0a），修复版一致。CRLF 续行也如此。这是原版实际测量，不是推测预期。

另覆盖 12 个较早无关 Include 控制（续行 LF/CRLF × 子 EOF/LF/CRLF × 较早 Include LF/CRLF）；9 个原始 elderberry-42! 子/父结尾组合；27 个 rambutan 子/中/根结尾组合；3 个完整引号控制和 3 个直接文件 bilberry-7! 控制。原版只累加子文件与包含祖先的结尾，由内向外；不加较早无关 Include。完整引号不追加结尾。12 个兄弟控制基线不同、修复一致；其他组合此前已一致。

控制规则保留 apple（98101，PUT 赋 TX.fruit=pear）、plum（98102，URI 匹配）、readback（98104，TX 匹配且 logdata 为 pear）、终端 98103（赋 TX.late=medlar）。命中消息顺序为 98101、98102、98104、98103；未命中仅 98102。每次新命中 TX 为 pear/medlar，未命中均缺失。最小夹具仅含 76212；声明映射见生成器及 manifest，无静默省略。

unknown-action 与末尾标签后继续声明均拒绝；原版给出子文件、行及预期 action，Rust 给出子文件、行及 unsupported action unknown 或 invalid action list。不要求措辞/内部列号一致。原始原版错误为 hex，Rust 同时保留 Display hex 和结构化 Debug。

## 规范化与局限

MSG 保留规则 ID、消息、logdata 的精确字节 hex 及顺序；VALUE 保留 TX 字节与缺失/空值区别。仅规范化加载计数和阶段成功表示；原版返回值原样保留。TX 0/1/2 映射每客户端三次新事务，无需时间戳或随机 ID。原版宿主日志回调静默，仅读取公开保留 m_rulesMessages 的 m_rule.m_ruleId、m_message、m_data；未对照审计/服务器日志。Rust None logdata 对应原版空字符串，不推及其他场景。

未覆盖 memory Include、较早连接文件的 suffix/control/comment 差异、阶段 2/请求体/响应、持久状态、通用加载/错误等价或完整日志。这些旧 Gap 保持开放，不推定同根因或全局兼容。

§6.4：本工作无产品修改、无新增 Rust unsafe/FFI 包装；保存的相关产品差异仅为安全 Rust 祖先遍历。临时 C++ 参考客户端不是生产包装，也不构成 Safety 证据；最终 head 的独立范围核对仍由作者/审查负责。

归档仅含源码、可执行 shell 脚本、生成器、物理夹具、锁文件、原始文本输出、有限来源信息与哈希；无二进制、目标文件、target 或缓存。
