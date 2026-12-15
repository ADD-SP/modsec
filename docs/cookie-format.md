# Cookie format behavior

The public v3.0.17 loader accepts `0`, `2`, `3`, and harmless leading-zero
`00`; it rejects `1`, a missing value, and `fruit`. The Rust loader retains
these accepted numeric metadata values. Public-rule observations confirm
formats 0, 2, and 3 match the same synthetic `fruit=pear` named-cookie selector.
This is one ordinary projection only; `00` was measured for loading only, and
no broader cookie parsing behavior is inferred. Explicit
host-supplied arguments remain their own request input. No credentials,
session data, security probes, or network targets are involved.

## Cookie 格式行为

公开版 v3.0.17 加载器接受 `0`、`2`、`3` 和无害前导零形式 `00`；拒绝 `1`、缺失值及
`fruit`。Rust 加载器保留这些已接受的数值元数据。公共规则观测确认，格式 0、2、3
均匹配合成 `fruit=pear` 的命名 Cookie 选择器；这仅覆盖一个普通投影。`00` 实测仅确认可加载，
不据此推断更广泛的 Cookie 解析行为。宿主显式提供的参数仍是独立请求输入。观察不涉及
凭据、会话数据、安全探测或网络目标。
