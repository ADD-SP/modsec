# T-1606 整组头名称配对重放

## 设计与范围

规则求值器已为普通未链式集合规则逐匹配候选重放 TX 副作用。最初将整组 `REQUEST_HEADERS_NAMES` 和 `RESPONSE_HEADERS_NAMES` 纳入该路径，但仍使用 Rust 输入切片顺序。配对运行显示所有候选副作用均有执行，但候选顺序以及最终直接 `msg`/`logdata` 与 v3.0.17 不同。根因在变量解析：整组和键控 NAMES 直接遍历宿主切片，而普通头集合通过 `header_indices()` 投影公开原生字典顺序。

`variables::header_names` 现在通过既有辅助函数投影物理索引，使无键整组请求/响应 NAMES 保留原始名称字节和字典顺序；键控 NAMES 路径保持不变。这是通用集合顺序修复，不是针对测试输入的分支。辅助函数实现及 FFI 契约未改动。整组 NAMES 解析现在依赖既有 C++ 辅助函数和 Rust unsafe 调用边界；`variables::header_indices` 及其对 `modsec_header_indices` 的调用属于受影响的 §6.4 验证对象。已通知 Driver 安排独立安全验证；没有新增 unsafe 代码。

## 复现

仅使用本目录中的本地合成文件。原生客户端调用 v3.0.17 公开 C++ API；Rust 客户端调用公开 `Engine`/`Transaction` API。运行两端：

```sh
verification/t1606-header-name-replay/reproduce.sh
python3 verification/t1606-header-name-replay/compare.py
```

脚本记录 `pkg-config --modversion modsecurity`（3.0.17），以 `c++ -std=c++17 -O0 -Wall -Wextra -Werror` 及已安装的 `pkg-config` 参数编译客户端，随后在原生端与 Rust 端运行相同的四个物理 `.conf` 文件及 TSV。`Cargo.toml` 是独立的本地路径验证项目，使用自身锁文件；引擎工作区未增加依赖。`compare.py` 对比直接规则 `86101` 与后续读者规则 `86102` 的 `msg`/`data`，以及 TX 命中数、trace、label 和 value。

`new.tsv` 包含研究提供的 12 个公开 fruit-label 行，以及第 13 个字面非匹配名称边界用例（`Other=pear`）。输入覆盖 A,B,A 拼写及重复名称变体、反向顺序、唯一名称、空头、单头、新事务、不同头值和 lowercase 转换。头值与名称相互独立。四个 `*-names-*` 配置覆盖请求/响应 NAMES 及有无 lowercase。`fruit.tsv` 是独立的字面 Apricot/Guava 匹配/未匹配数据集，覆盖正向、反向、partial 及真正的名称未匹配 `Mango`/`Lychee`；另有四个 `*-fruit-*` 配置覆盖相同阶段和 lowercase 控制组。

`response-order-control.*` 夹具根据 #824 评论 7760290406 公开描述的正例行（`z-Pantry=quince;A-Crate=fig;Z-PANTRY=date;z-Pantry=`）及公开规则 ID 825333/825533 重构。它是根据公开行和 ID 的重构，不声称拿到了不可访问的原始私有工件。修复后，直接响应 `msg` 和 `logdata` 均如原生实现报告 `A-Crate=A-Crate`；before/replay-only Rust 输出仍保留先前 `z-Pantry=z-Pantry` 差异。

## 配对结果与局限

环境：Linux，`pkg-config modsecurity` 3.0.17；stable Rust `--offline --locked`；C++17。原生公开输出显示 `LOAD 3 ERROR `（加载计数为 3，解析错误字符串为空；这并非加载失败），随后继续运行事务。原生和 Rust 原始 stdout 保存在 `outcomes/`。`compare.py` 显示四个 `*-names-*` 配置各 13/13 行一致（52 组），四个 `*-fruit-*` 配置各 8/8 行一致（32 组），另核对 #824 响应控制 ID 825333/825533。NAMES 用例分别比较直接规则 `86101` 与后续读取规则 `86102` 的 `msg`/`data`，以及 TX 命中数、trace、label 和 value。

已本地核实所提供官方源码归档 SHA-256（`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`）及已安装库身份。`environment.txt` 记录编译器、运行时/库哈希和环境；保留了 ModSecurity 官方 Apache-2.0 许可证、libstdc++ 版权/运行时例外文本及本地 ModSecurity 发布 `CHANGES` 元数据。本地发布说明包含已发布安全公告标识；由于本任务离线，未查询在线公告数据库。未引入或升级依赖；未运行 `cargo audit` 或 `cargo deny`。

前后版本证据：`outcomes/*rust-before.txt` 是基于父提交 `9ff2af01407f76338987a72ee2164aadb55d1713` 的同一 Rust harness/输入；`outcomes/*rust-replay-only.txt` 是基于仅重放检查点 `17001fd3e84d6845b8708e58634bfe8bc043ca81` 的同一物理 harness/输入。当前结果包含顺序修复。当前实现与原生 oracle 在每种模式均为 13/13 行语义一致。保留了前述版本的输出，包括差异，不将其宣称为通过。

这是作者定向证据，不是完整 v3.0.17 兼容性证明或独立审查。本增量未修改头值、键控选择器、链或直接宿主读回。既有整组无键、键控 #808/#826、链、宿主读回 #824 及直接上下文回归均保留。
