# T-1378：JSON 非文件上限策略失败时保留 REQBODY_ERROR 标志

本补充仅处理该标志，不改变请求体检查、解析器状态、诊断文本或非文件上限策略。Rust 复现源码 SHA：`e9df28a7cd0a5a1977758e86d0dd4375339096ed`。T-1318 原夹具和限制仍有效。

## 复现

共享物理文件 `reqbody-error-native.conf` 显式设置请求体访问、总上限1024、非文件上限16、Reject策略、阶段1 JSON选择、阶段2 REQBODY_ERROR快照/日志数据以及阶段5直接消费；无连接阶段。C++17 公共客户端发送 POST /fruit?q=plum HTTP/1.1，先添加 Content-Type，再添加精确 Content-Length，并保留原版公开 RuleMessage 日志数据及宿主干预观测。原版为 /usr/local 未修改的 ModSecurity v3.0.17；源码归档 SHA256：f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50。

```sh
g++ -std=c++17 -Wall -Wextra -Werror verification/gaps/t1318/inbound-error-native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/native-error
/tmp/native-error verification/gaps/t1318/reqbody-error-native.conf "$PWD/verification/gaps/t1318" > /tmp/native.out 2>/tmp/native.err
cargo test -p modsec --test request_fields json_no_files_policy_failure_is_directly_consumable_without_host_intervention --locked -- --exact
```

原版用例包括恰好达到上限的 pear（16字节）、超限 peach 和 grape（均17字节）、新事务 pear，以及未选择 JSON 的 text/plain peach。保留的原版客户端使用 cap17 配置重跑：17字节 peach 和 grape 均被接受，日志为 `error=0;message=`。配对原始输出为 cap16 的 `reqbody-error-native.stdout` 和 cap17 的 `reqbody-error-native-cap17.stdout`，并有对应 stderr 文件；早期 T-1318 证据含上限内 fig。Rust 永久回归测试 cap16 下 pear/peach，阶段2和5直接消费 REQBODY_ERROR 条件，核对精确日志数据、Continue 宿主结果及超限字段未解析。

## 观察与修复

原版 peach 的公开消息日志数据为 `error=1;message=Request body excluding files is bigger than the maximum expected.`；阶段5直接消费为 `error=1`。pear 和未选择的 plain peach 为 `error=0;message=`。原版请求体处理返回1、无干预、状态200。

修复前 Rust 类型化访问和条件匹配对超限 peach 为 true，但保留日志数据将标志展开为 `0`：事务宏路径未投影 REQBODY_ERROR。Rust 现在保留 absent/false/true 宏状态，并根据请求体检查及最终请求体错误更新，独立于处理器错误状态。回归核对条件、精确日志数据、阶段5、宿主 Continue、超限字段未解析及 pear false 控制。

原版原始输出和 stderr 为 reqbody-error-native.stdout/stderr。本结果为作者验证，非独立审查。未声称覆盖 XML、多部分、响应体检查或总上限失败。

上限边界补充：`grape.json` 精确为17字节（无尾随换行）。原版公共客户端确认 cap16 grape 输出 `error=1` 及相同非文件上限消息，阶段5为 `error=1`；cap17 peach 和 grape 均输出 `error=0;message=`。
