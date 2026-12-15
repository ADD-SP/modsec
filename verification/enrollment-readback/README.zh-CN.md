# Rust enrollment readback KAT

此验证工具通过 `modsec::Engine` 加载两个内置合成文本：空输入和简短的 fruit 配置。输出按阶段汇总的顶层登记数、链规则组数、缺少 ID 的数量及有效设置。阶段计数独立于源读取回执。结果不包含规则 ID 或规则文本。本工具不读取文件、不接受调用方配置、不加载 profile，也不处理流量。

在仓库根目录运行：

```sh
cargo test -p enrollment-readback --locked
cargo run -p enrollment-readback --locked
```

库接口 `summarize` 接受可信的内存文本，通过公开 API 加载，并返回同一个不可变 `RuleSet` 及汇总结果。将来针对 profile 的调用方应保持独立并明确标记为可信；本 KAT 二进制始终只运行两个固定输入。

## 已知答案预期

空输入登记的规则组、链和缺失 ID 均为零；有效参数上限为 1000，分隔符为 `&`，响应体访问关闭。fruit 输入保留一个 phase 1 组、两个 phase 2 组、一个链和零个缺失 ID。其有效设置为引擎 On、参数上限 77、分隔符 `;`、请求体访问 Off、响应体访问 On。

## 固定 CRS 仅加载模式

运行 `cargo run -p enrollment-readback --locked -- fixed-crs-load-only`，先核验唯一固定根 `verification/crs_offline/fixed-startup-profile.conf`（2165 字节，SHA-256 `0f3d3ac350a72f77e903ce148955de982c9e7a637cc5913bd06fd4224e757165`），再调用公开 API `Engine::load_file_with_receipt`。该可信根保留 `/opt/owasp-crs-4.31.0` 的 setup 和 27 个有序 Includes，随后追加五项固定启动设置，响应体访问最后。要求恰有 29 个成功读取收据，且根文件收据字节与预先核验字节相同。不接受调用方指定路径，也不执行阶段。

输出仅包含聚合值：读取收据数、保留组数、已登记 `(phase, 声明的数字 ID)` 桶数、缺失 ID 数、链起始规则数，以及从返回的同一 `RuleSet` 读取的五项有效设置。ID 多重集摘要为排序后的 `phase:id:multiplicity` 行（每行 LF 结尾）UTF-8 拼接字节的 SHA-256；不输出任何单个 ID。源文件不可用、身份/收据不符、加载失败或摘要不可用均为不可用并非零退出，绝不能将失败观察视为相等。本模式仅是加载观察，不证明完整配置行为兼容性。
