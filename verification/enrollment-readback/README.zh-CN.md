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
