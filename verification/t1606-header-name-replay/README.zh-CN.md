# T-1606 整组头名称配对重放

## 设计与范围

规则求值器已为普通未链式集合规则逐匹配候选重放 TX 副作用。最初将整组 `REQUEST_HEADERS_NAMES` 和 `RESPONSE_HEADERS_NAMES` 纳入该路径，但仍使用 Rust 输入切片顺序。配对运行显示所有候选副作用均有执行，但候选顺序以及最终直接 `msg`/`logdata` 与 v3.0.17 不同。根因在变量解析：整组和键控 NAMES 直接遍历宿主切片，而普通头集合通过 `header_indices()` 投影公开原生字典顺序。

`variables::header_names` 现在通过既有辅助函数投影物理索引，使整组及键控请求/响应 NAMES 保留原始名称字节和字典顺序。这是通用集合顺序修复，不是针对测试输入的分支。辅助函数实现及 FFI 契约未改动。但 NAMES 解析现在依赖既有 C++ 辅助函数和 Rust unsafe 调用边界；`variables::header_indices` 及其对 `modsec_header_indices` 的调用属于受影响的 §6.4 验证对象。已通知 Driver 安排独立安全验证；没有新增 unsafe 代码。

## 复现

仅使用本目录中的本地合成文件。原生客户端调用 v3.0.17 公开 C++ API；Rust 客户端调用公开 `Engine`/`Transaction` API。运行两端：

```sh
verification/t1606-header-name-replay/reproduce.sh
python3 verification/t1606-header-name-replay/compare.py
```

脚本记录 `pkg-config --modversion modsecurity`（3.0.17），以 `c++ -std=c++17 -O0 -Wall -Wextra -Werror` 及已安装的 `pkg-config` 参数编译客户端，随后在原生端与 Rust 端运行相同的四个物理 `.conf` 文件及 TSV。`Cargo.toml` 是独立的本地路径验证项目，使用自身锁文件；引擎工作区未增加依赖。`compare.py` 对比直接规则 `86101` 与后续读者规则 `86102` 的 `msg`/`data`，以及 TX 命中数、trace、label 和 value。

`new.tsv` 包含研究提供的 12 个公开 fruit-label 行，以及第 13 个字面非匹配名称边界用例（`Other=pear`）。输入覆盖 A,B,A 拼写及重复名称变体、反向顺序、唯一名称、空头、单头、新事务、不同头值和 lowercase 转换。头值与名称相互独立。四个配置覆盖请求/响应 NAMES，以及有无 lowercase。`original-*` 文件保留先前的值选择器控制组；本增量未修改这些行为。

## 配对结果与局限

环境：Linux，`pkg-config modsecurity` 3.0.17；stable Rust `--offline --locked`；C++17。原生公开输出显示 `LOAD 3 ERROR `（加载计数为 3，解析错误字符串为空；这并非加载失败），并继续执行 13 个事务。原生及当前 Rust 原始 stdout 保存在 `outcomes/`。`compare.py` 显示四种配置每种 13/13 行一致（共 52 组配对结果），分别比较直接 `msg`/`data` 与后续 `msg`/`data`/TX 观测。

前后版本证据：`outcomes/*rust-before.txt` 是基于父提交 `9ff2af01407f76338987a72ee2164aadb55d1713` 的同一 Rust harness/输入；`outcomes/*rust-replay-only.txt` 是基于仅重放检查点 `17001fd3e84d6845b8708e58634bfe8bc043ca81` 的同一物理 harness/输入。当前结果包含顺序修复。当前实现与原生 oracle 在每种模式均为 13/13 行语义一致。保留了前述版本的输出，包括差异，不将其宣称为通过。

这是作者定向证据，不是完整 v3.0.17 兼容性证明或独立审查。本增量未修改头值、键控选择器、链或直接宿主读回。既有整组无键、键控 #808/#826、链、宿主读回 #824 及直接上下文回归均保留。
