# ModSecurity 参考实现批量观测

`tools/reference-capture` 是一个仅在本地使用的批量观测工具，针对预装且
未经修改的 ModSecurity 3.0.17 库。它仅使用公开 C++ API，不会链接到生产
Rust crate。请在仓库根目录构建和运行：

```sh
tools/reference-capture/build.sh
tools/reference-capture/reference-capture tools/reference-capture/fixtures/batch.tsv
```

TSV 清单每行格式为 `case_id<TAB>rules_path`，路径相对于当前工作目录。
每个用例加载一个规则文件，并保留原始解析诊断和加载返回值；仅在加载成功
后，才运行固定的、良性合成 localhost 事务。每行 JSON 记录用例标识、规则
路径、加载结果/诊断，以及连接、URI、请求/响应和日志 API 调用的整数返回值。
加载失败属于参考实现观测结果，不属于工具故障。清单行格式错误、清单不可读
以及运行库版本不是 3.0.17 属于工具错误。

夹具刻意覆盖一条良性接受规则和一条非法规则。它们不会发起网络请求或发送外部
流量。请勿在夹具中放入机密、真实用户数据或外部来源流量。

## 观测局限

此初始捕获阶段不判定兼容性，也不与 Rust 引擎比较。仅凭 API 返回值无法说明
匹配规则、捕获内容、变量/集合状态、动作、干预、审计/错误日志或跨事务状态；
本工具尚未捕获这些观测。请求和响应正文为空，因此夹具不能证明正文处理行为。
工具不会插桩或修改 ModSecurity。阶段整数按原样记录，不解释为兼容性结论。
