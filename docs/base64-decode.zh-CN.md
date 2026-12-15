# `t:base64Decode` 对普通换行格式输入的支持

内置转换按标准 Base64 字节解码，并允许符号之间出现 ASCII 空格、制表符、CR、LF、垂直制表符和换页符（包括 text/plain 折行值）。移除空白后仍验证填充语法。语法无效时原始字节不变地返回；解码以字节为单位，不要求 UTF-8。`base64DecodeExt` 仍是独立的宽松转换，`base64Encode` 仍输出标准填充格式。

合成 TX 值示例：`YXBw\n bGU=` 解码为字节 `apple`。规则可对事务本地变量应用 `t:base64Decode` 后再比较。永久测试覆盖连续/含空白形式、无效语法回退、字节方向及 Ext 兼容性。

## §5.5 参考记录

稳定本地回归位于 `crates/modsec/src/transformations.rs` 的 `base64_decode_accepts_line_whitespace_and_preserves_invalid_input`。输入是 `apple` 的合成 Base64 编码及二进制 `AP8=`。预期：折行和连续编码均得到 `apple`；无效填充/字符/不完整编码逐字节原样返回；`AP8=` 得到 `[0,255]`；Ext 仍可调用且保持宽松行为。范围仅为转换 API，不宣称一般引擎等价。实现检出中执行 `cargo test -p modsec --lib base64_decode --locked`（2 项通过）。
