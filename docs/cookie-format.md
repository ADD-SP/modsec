# Cookie format behavior

The v3.0.17 generated lexer defines the SecCookieFormat argument as [0-9]+; its parser explicitly rejects numeric value 1 as unsupported. This is a decimal-integer grammar with a reserved value, not a finite list of labels. The Rust implementation retains values representable as u64 except 1. Local native public-loader probes accepted 0, 2, 3, 4, 255, 256, 999999999999, 00, 0002, and u64::MAX; they rejected 1, 01, overflow above u64::MAX, -1, missing input, and fruit. Those probes demonstrate ordinary values and boundaries, not every possible input or native overflow semantics; Rust's explicit u64 bound must not be mistaken for a proven native upper bound.

For the ordinary selector projection, public v3.0.17 and Rust both select synthetic fruit=pear from Cookie: color=green; fruit=pear; color=blue; empty= under numeric formats 0, 2, 3, and 4. A separate public-API probe confirms a deny for REQUEST_COOKIES:fruit on the simple Cookie: fruit=pear input under 0, 2, and 3. No projection beyond those exact tested cases is inferred. Explicit host-supplied arguments remain their own request input. These observations use only synthetic fruit labels, with no credentials, session data, security probes, or network targets.

## Cookie 格式行为

v3.0.17 的生成词法分析器将 SecCookieFormat 参数定义为 [0-9]+；其解析器明确拒绝数值 1（尚不支持）。因此这是带保留值的十进制整数语法，而非有限标签列表。Rust 实现保留可由 u64 表示且不等于 1 的值。本地原生公开加载器探测接受了 0、2、3、4、255、256、999999999999、00、0002 和 u64::MAX；拒绝 1、01、超过 u64::MAX 的溢出值、-1、缺失值及 fruit。这些探测证明了普通值和边界，不代表覆盖所有输入，也不证明原生实现的溢出上限；Rust 明确的 u64 上限不能视为已证明的原生上限。

对于普通选择器投影，公开版 v3.0.17 与 Rust 在数值格式 0、2、3、4 下，均从 Cookie: color=green; fruit=pear; color=blue; empty= 选择合成值 fruit=pear。另一个公开 API 探测确认，在简单输入 Cookie: fruit=pear 下，格式 0、2、3 的 REQUEST_COOKIES:fruit 均触发拒绝。不会从这些精确测试用例推断其他投影行为。宿主显式提供的参数仍是独立请求输入。观察仅使用合成水果标签，不涉及凭据、会话数据、安全探测或网络目标。
