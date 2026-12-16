# T-1709 物理 EOF 续行复现

这是针对公开 PR #868 评论 7764488520 所报文件/内存物理续行差异所做的小型、独立、无害本地复现。它重建了公开展示的 `quince-8!#2` 用例及另外两个合成水果标签；并非原始私有 43 文件语料，也不声称逐字节重现了该报告的全部源输入。

## 输入与观测

`fixtures/` 包含 24 个成对矩阵规则和一个精确公开最小输入（`public-minimal.conf`）；该单独最小输入无最终换行：四个普通标签（`quince-8!#2`、`pomelo.note_6!`、`rambutan`、`guava,durian`）。前三个重建公开报告的 18 例矩阵维度；逗号标签另增加六项永久边界回归、LF/CRLF 内部前缀及 EOF/LF/CRLF 物理后缀。`fixture-hashes.txt` 校验精确文件字节。原生驱动通过内存和文件两种方式加载每个相同夹具，再运行新建 PATCH / GET / PATCH 事务。它断言成功加载、有序规则 ID/消息、保留消息和 data 字节（stdout 中十六进制表示）及空 logdata。前置 `setvar:tx.fruit=pear` 和后续 `TX:fruit @streq pear` 规则验证读回/动作顺序。PATCH 的消息 ID 为 `[87501,87502,87503,87421]`；GET 为 `[87502]`；新鲜 PATCH 重复首个序列。`native.stdout` 保留全部 50 组；`native.stderr` 保留原生日志（有意未安装 connector 回调）。原生命令报告 `groups=50 failures=0`。

Rust 配对测试为 `crates/modsec/tests/final_unterminated_continued_action.rs::continued_terminal_messages_match_for_file_and_memory_eof_endings`，使用相同的 24 种夹具维度，另有精确公开最小输入回归覆盖两种加载路径；断言消息保留、不匹配方法及新鲜事务。`rust-prior.log` 是在实际修复前检出 `2ffe881383ac63e88028a931505c3ae095dae9bf` 上的预期失败，使用 `/tmp/t1709-prior-target`；首个文件用例因 `line 5: invalid action list` 失败。`rust-prior-minimal.log` 记录修复前精确公开最小输入因 `line 2: invalid action list` 而失败。`rust-corrected.log` 是修复后的检查点测试运行（`CARGO_TARGET_DIR=/tmp/t1709-corrected-target`）：11 项通过，无忽略/过滤测试。同一测试目标已有未知动作和后续声明拒绝、历史 pear/citrus 及 include 行为控制。另一个 include EOF 测试验证续行规则接受及带来源路径的强类型未知动作诊断。

## 复现命令

在仓库根目录、使用提供的本地 ModSecurity v3.0.17 安装：

```sh
pkg-config --modversion modsecurity
c++ -std=c++17 -Wall -Wextra -Werror verification/gaps/evidence/T-1709/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/t1709-native
/tmp/t1709-native > /tmp/t1709-native.stdout 2> /tmp/t1709-native.stderr
cargo test -p modsec --test final_unterminated_continued_action --locked
```

原生驱动会在 `fixtures/` 下重新生成同样的夹具；`validate_fixtures.py` 验证矩阵和公开最小输入字节；使用 `sha256sum -c verification/gaps/evidence/T-1709/fixture-hashes.txt` 比较哈希。原生 `pkg-config --modversion modsecurity` 返回 `3.0.17`。仅使用本地合成规则和回环事务元数据。未使用外部目标、流量、安全配置、插桩或私有工件。

此复现仅验证所述有限范围的根因，不覆盖任意语法、原生完整原始语料、独立报告的全部 18 个逐字节原始变体或独立审查。详见双语 `FINAL-ACTION-DELIMITER-001` gap 记录中的公开报告和限制。
