# Cookie format behavior

The public v3.0.17 loader accepts `0`, `2`, `3`, and harmless leading-zero
`00`; it rejects `1`, a missing value, and `fruit`. The Rust loader retains
these accepted numeric metadata values. Existing public-rule observations
confirm formats 0 and 2 produce the same named-cookie selector result for
synthetic color/fruit cookies. The measured 3 and 00 cases establish loading
only; no distinct cookie parsing behavior is inferred for them. Explicit
host-supplied arguments remain their own request input. No credentials,
session data, security probes, or network targets are involved.

## Cookie 格式行为

公开版 v3.0.17 加载器接受 `0`、`2`、`3` 和无害前导零形式 `00`；拒绝 `1`、缺失值及
`fruit`。Rust 加载器保留这些已接受的数值元数据。既有公共规则观测确认，格式 0 和 2
对合成颜色/水果 Cookie 的命名选择器产生相同结果。格式 3 和 00 的实测仅确认可加载；
不据此推断其 Cookie 解析行为有所不同。宿主显式提供的参数仍是独立请求输入。观察不涉及
凭据、会话数据、安全探测或网络目标。
