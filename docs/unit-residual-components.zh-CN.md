# 普通 UNIT 剩余组件支持

`verification-components` 功能提供
`ByteRange::initialize_component(&[u8])`，分别返回实际匹配器和强类型初始化结果。
生产环境使用 `ByteRange::parse`：非法参数仍使规则加载失败。发生错误后，
已完成项目保留在组件表内；错误项目及后续项目不会插入。
空输入永不匹配；全零表匹配所有非空输入。

`@geoLookup` 与 v3.0.17 一样接受并忽略操作符参数，不将其展开为查询地址。
查询仍使用选定的输入值及已配置的本地数据库。未配置数据库时不匹配。
本变更不添加主机名解析、网络访问或数据库设置。

以下命令只重放四个此前未成对执行的普通 UNIT 位置：

```sh
verification/unit-replay/reproduce_residual_operators.sh /tmp/unit-residuals
```

选择器对照 T2844 验证两个未修改源文件及确切记录，保留原始预期和源字节，
记录两端公开 API 的实际观测。不执行此前已成对执行的 3,939 个位置。
原版初始化失败与随后对已定义初始化表的求值分开记录。
上游 UNIT 加载器在转换前截断原始 NUL 字符串；引擎字节 API 本身不截断 NUL。

十二个安全语言操作符或正则位置继续保留，不以合成输入替换任何原始输入。
独立的惰性已知答案及故障控制不加入官方计数。初始化接纳与组件布尔结果不同；
本结果不宣称完整阶段、日志或状态兼容。未关闭的审查记录见
`verification/gaps/UNIT-RESIDUAL-PUBLIC-API-001.json`。
