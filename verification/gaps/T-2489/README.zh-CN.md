# 普通字符引用字节对照（T-2489）

## 范围与结果

在原始分支 `cf79ced3b9015d8bc4369a1570d68e728172d300` 上，25 个普通水果标签转换输入中有 7 个输出与未修改的已安装 ModSecurity 3.0.17 不同。修复后 25 个全部一致，原始输出见 `native.txt`、`rust-before.txt`、`rust-after.txt`。这是有界证据，不代表完整 htmlEntityDecode 兼容性。TSV 每行为 `编号<TAB>输入<TAB>预期`；文件按 Latin-1 字节保存（含一个预期 NBSP 字节），不是 UTF-8。输出字节未作规范化。

`native.cpp` 调用发行版公开的 `Transformation::instantiate` / `transform` API，输出运行时版本、原生变更标志、输出宽度与完整十六进制，不使用事务或策略谓词。永久 Rust 回归调用公开的 `apply_transformations`，逐例断言字节，并输出宽度、十六进制和按字节比较计算的变更数。原生：25 例、16 次变更、0 个预期差异；原 Rust：25 例、10 次变更、7 个差异；修复后 Rust：25 例、16 次变更、0 个差异。

现有 44 个名称与发行版源码表一致（完整名称、ASCII 大小写不敏感）。实测普通句点、逗号、加号和 NBSP，不扩展名称集合。未知完整名称保持原样；已识别名称或数字串后的分号可省略。数字引用输出单字节，不输出 UTF-8；累积数字按照正数 `strtol` 在平台 C `LONG_MAX` 处饱和，然后收窄为无符号字节。本矩阵覆盖输出普通字母的十进制 80、336 及十六进制 0x50、0x150；大整数饱和和其他平台仅依据源码，未独立实测。

不包含标记文本、检测器检查、过滤行为、官方夹具执行、网络流量、插桩或安全探测。历史 UNIT-TRANSFORM 条目不据此关闭。没有新增依赖或公开 API 变更。生产改动全部为安全 Rust；没有直接或间接受影响的项目自写 FFI/unsafe 对象或契约：独立转换的字节切片/Cow 契约及调用者不变。`std::ffi::c_long` 仅为整数别名，不是 FFI 调用。

## 复现

在仓库根目录，沿用继承的 Cargo 配置：

```sh
bash verification/gaps/T-2489/environment.sh
g++ -std=c++17 -I/opt/modsecurity-3.0.17 verification/gaps/T-2489/native.cpp -o /tmp/t2489-native $(pkg-config --cflags --libs modsecurity)
/tmp/t2489-native verification/gaps/T-2489/cases.tsv
cargo test -p modsec --test phase1 ordinary_fruit_character_reference_bytes --locked -- --nocapture
```

`environment.txt` 保存工具版本、参考库/归档哈希以及与原始归档一致的源码/头文件哈希。归档 SHA-256 符合附录 A。参考实现未修改、未插桩。基线仅向原始版本添加公开 API 测试取得；修复后结果使用本增量生产改动。构建、测试、格式及 Clippy 证据按发布版本分别记录，不从本矩阵推断。
