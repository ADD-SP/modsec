# 规则自身 expirevar 日志证据（T-3424）

仅使用本地合成事务；基准为已安装且未修改的 ModSecurity v3.0.17。
`environment.txt` 记录来源、动态链接和工具版本。未插桩或变更依赖。
输入与原始输出一并保存；`rust-before-lib.out` 为 f0004632 上实际失败记录。

在仓库根目录执行英文 README 中的命令。分别将输入替换为
`{ip,global,resource}-{0,60,none}.conf`、`updated.conf`、`bytes.conf` 和
`global-colon-out-of-scope.conf`。bytes 输入可另加 `bytes` 参数，提供
`ff 25 7b 54 58 2e 66 72 75 69 74 7d 00` 请求头；默认值为 `%{TX.fruit}`。
原生客户端设置无操作公开日志回调以消除诊断噪声，再读取保留消息；
Rust 客户端还输出原始 logdata 字节。ASCII 情况比较规则 ID、消息、
logdata、tag 及后续成员读取；忽略版本、加载和阶段格式。Rust 字符串视图
对非 UTF-8 值有损，字节 API 和原生原始输出保留字节。

已知答案：原反例自身/后续 data 为 `d=pear` / `later=`；所有矩阵自身
值为 `pear|pear|plum|GET`，仅零 TTL 使后续成员为空；更新动作值为
`pear||plum`；字节用例包含两份原样请求头和后缀 `plum`。永久公开 API
测试断言这些结果。这些客户端仅作观测，不是通用对照或规范化工具。

Gap 记录限定未验证范围，包括另行保存的 GLOBAL 冒号宏错误。
错误路径测试断言结构化错误，不声称原生错误措辞相同。英文 README
提供完整复现命令；测试无需外部网络、时钟修改或插桩。
