# T-1379：未加引号 `SecWebAppId` 前缀报告

- **类别/状态：** 已调查；按重建的字面输入未能复现所报告差异。此为排除证据，不是引擎语义变更。
- **保留原始报告：** 公开 #729 / #7753781452，集成源码 SHA `1a897f2a605cfec5faea895d1367f7c495ca8c37`：报告称 (a) `SecWebAppId mango` 前有两个空格并以 LF 结尾，及 (b) 指令前有两个空白 LF 行时，原生返回 `-1` 而 Rust 接受。报告注明字节可能并非原始字节；本次未提供原文件。不得将这些重建输入视为原始输入的证明。
- **精确重建输入（UTF-8/ASCII 字节）：**
  - `two-spaces`：可见形式 `  SecWebAppId mango\n`；长度 20；SHA-256 `d0a4cf69e9a4f162a3bc4798d823fe2f37e25d21eeec03af002ee248df055313`。
  - `two-blank-lines`：可见形式 `\n\nSecWebAppId mango\n`；长度 20；SHA-256 `4672fd969edee35978f690debace10c2f978bd3cb76b46669260938bca0ce9f0`。
  - 对照：`SecWebAppId mango\n` 长度 18，SHA-256 `b4f899b7bc6475a044ac6bed2b590a1db3d98f2c685fdcc50e2bacc11e6f4479`；`SecWebAppId "apple"\n` 长度 20，SHA-256 `a453da7d758f26484040025bb1b910f51d943fd0277d259015d39b04c1f9357b`；`SecWebAppId pear\n` 长度 17，SHA-256 `44a8fab72decc2896aaca00ad265949243a6b98bf9ee53f40ac50c5dd5f7d17f`；` SecWebAppId mango\n` 长度 19，SHA-256 `60e396280d499008affb113b50bf01d9f7561cea1723bfbdc62b69fbd680ceea`。
- **环境/来源：** 工作区检出 `e9df28a7cd0a5a1977758e86d0dd4375339096ed`；安装的原生包 `pkg-config modsecurity` 版本 3.0.17；源码 `/opt/modsecurity-3.0.17`。Rust 测试针对该 SHA 上的 Engine。未使用插桩、事务、外部流量、制表符或非 ASCII 输入。
- **方法/结果：** 上述每个字节串均原样写入独立 `/tmp/*.conf`。C++17 程序实例化公开 `modsecurity::ModSecurity` 和 `modsecurity::RulesSet`，调用 `loadFromUri(argv[1])`，打印整数及 `getParserError()`。编译：`g++ -std=c++17 /tmp/probe.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/probe`；运行 `/tmp/probe /tmp/<case>.conf`。六例原始结果均为整数 `0`，解析器错误为空。Rust 公开 `Engine.load_file` 对相同物理文件均返回接受。临时 Rust 示例（运行后已删除）逐路径输出 `accepted`。每次命令使用新建加载器/RulesSet；永久聚焦回归对以上六例重复内存加载。
- **复现命令：** `cargo test -p modsec --test web_app_id webappid_bare_label_accepts_leading_whitespace_and_blank_lines -- --exact`。断言上述六种内存输入均接受。本次未尝试原生内存加载：本次探测的公开原生 `RulesSet` 接口提供 URI 加载，未确认对应内存加载 API。
- **局限/结论：** 字面重建未复现报告差异。两端均接受两种报告形式及所列对照，因此未改变解析或准入语义。报告可能依赖不可用的原始字节、其他集成/路径或环境。这是有限范围的排除证据，不代表所有前导空白或所有标签形式均兼容。
