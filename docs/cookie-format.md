# Cookie format behavior

The loader accepts `SecCookieFormat 0` and `SecCookieFormat 2`; other values
are errors. The installed, unmodified ModSecurity v3.0.17 was probed through
public rule outcomes with benign color/fruit cookie values: formats 0 and 2
produced identical named-cookie selector results. Thus, for this observed
scope, the accepted directive is empirically inactive rather than a request
for a different parser. This engine retains that behavior: `REQUEST_COOKIES`
is derived from borrowed `Cookie` request headers using the same ordered
collection for either accepted value. Explicit host-supplied arguments remain
their own request input. No credentials, session data, security probes, or
network targets are involved in this observation.

## Cookie 格式行为

加载器接受 `SecCookieFormat 0` 和 `SecCookieFormat 2`；其他值会报错。通过无修改的
ModSecurity v3.0.17 公共规则结果，对无害的颜色/水果 Cookie 值进行探测：格式 0 和
格式 2 的命名 Cookie 选择器结果相同。因此，在此实测范围内，该已接受指令没有实际
解析效果，而不是切换到另一种解析器。本引擎保留这一行为：`REQUEST_COOKIES` 从借用的
`Cookie` 请求头生成，两种配置都使用相同的有序集合。宿主显式提供的参数仍是独立请求
输入。本观察不涉及凭据、会话数据、安全探测或网络目标。
