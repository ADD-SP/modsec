# `t:base64Decode` 对普通换行格式输入的支持

`t:base64Decode` 按标准 Base64 字节解码，接受 LF/CRLF 折行及末尾 ASCII 空格。开头或内部空格、制表符及其他语法错误会原样返回输入字节。填充仍会校验；解码按字节处理，不要求 UTF-8。`base64DecodeExt` 仍是独立的宽松转换，`base64Encode` 输出标准填充格式。

合成事务本地值 `YXBw\nbGU=` 解码为 `apple`；`YXBwbGU=  ` 也解码为 `apple`。` YXBwbGU=`、`YXBw bGU=` 和 `YXBw\tbGU=` 均保持不变。可通过现有转换 API 对 TX 值应用该转换。

## §5.5 参考记录

永久回归：`crates/modsec/src/transformations.rs` 中的 `base64_decode_accepts_line_folds_and_trailing_spaces_only`。输入为 `apple` 的合成编码；语法控制覆盖开头/内部/末尾换行空格、制表符、无效字符、填充及不完整输入。二进制控制 `AP8=` 解码为 `[0, 255]`。另有 Ext 兼容断言。此结果仅描述本地转换 API，不代表一般兼容性结论；未使用外部数据或网络流量。运行 `cargo test -p modsec --lib base64_decode --locked`。
