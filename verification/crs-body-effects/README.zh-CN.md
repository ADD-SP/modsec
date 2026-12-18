# 推荐 CRS 配置的响应体效果（T-2912）

## 设计与边界

这是有限范围的本地公开 API 观察探针，**不是兼容性判定器，也不是官方测试适配器**。未修改生产引擎。作为 #1404 启动读取证据的补充，本探针真正提交响应体，并为全新普通 GET 事务执行阶段 1–5，不重复请求 Reject 工作。基线依次包含未改动的 v3.0.17 推荐配置、CRS v4.31.0 setup 示例、全部 27 个排序规则文件，最后保留原有五项启动覆盖：

```apache
SecRuleEngine On
SecRequestBodyAccess On
SecResponseBodyAccess On
SecRequestBodyLimit 13107200
SecRequestBodyNoFilesLimit 131072
```

字节与顺序符合 T-2898 的推荐配置定义（检出 `faa99e12cc9d4b78509db6df3059eac04251fa4f`）。其余命名配置均追加明确的**合成控制项**，不能当作原基线。执行前记录源文件、data 和 unicode mapping 的哈希，执行后核对；未编辑上游文件。公开文件加载器直接加载 Includes，不展开替换规则。原生每个配置报告加载 861 条规则。Rust 示例仅依赖 Rust 引擎，不链接 libmodsecurity。

输入为制表符分隔的事务名、响应 Content-Type（`-` 表示省略）、生成体长度。双方生成相同确定性字节：普通/缺失 MIME 使用重复 `pear `，HTML 使用 `<p>pear</p>`，XML 使用 `<fruit>pear</fruit>`，JSON 使用 `{"fruit":"pear"}`，截取到指定长度。小型 HTML/XML/JSON 输入为完整普通文档。无外部流量。请求 GET `/fruit`，Host `fruit.invalid`，User-Agent `Local compatibility check`，Accept `*/*`，无请求体，响应状态 200。每个控制项复用一个加载后的规则集，每行建立独立事务。

## 复现

在指定镜像的仓库根目录执行，继承 Cargo 设置：

```sh
export CARGO_NET_OFFLINE=true
cargo build --locked --release -p modsec --example crs_body_effects
c++ -std=c++17 -Wall -Wextra -Werror verification/crs-body-effects/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/crs-body-native
python3 -m unittest discover -s verification/crs-body-effects -v
python3 verification/crs-body-effects/check_clients.py \
  --rust target/release/examples/crs_body_effects --native /tmp/crs-body-native
python3 verification/crs-body-effects/run.py /tmp/crs-body-results --large \
  --rust target/release/examples/crs_body_effects --native /tmp/crs-body-native
```

输出目录不得已存在。所有控制项执行小型输入，只有基线追加 524288/524289 字节 text/plain 体。双方客户端都强制长度上界。`run.py` 保留原始 stdout/stderr、配置字节、TSV 输入、二进制哈希、版本、源哈希及严格差异清单。完整观察后即成功退出，**即使存在差异**，不把差异判为兼容。解析器检查完整性、重复及非法记录；测试保留 absent/empty 区别，并明确识别不同观察。`check_clients.py` 真正运行双方客户端，验证 8 字节部分处理已知答案，以及各四种故障输入（错误分帧、超长、非数字长度、缺失配置）。

## 实际结果

代码版本 `f103cfbaaf369ddd2b9cf0aa242451afa7e4e74c`，基线 `e004aee19701ef9de863d23c588474fc4e8ffa43`；Rust 1.100.1、Cargo 1.100.1，安装的原版 ModSecurity 3.0.17。原始源码压缩包 SHA-256 已按任务书固定值核对。元数据和完整源哈希在 `evidence/`；`evidence/raw.tar.gz` 永久保留全部配置/输入/双方原始输出（不含可执行文件）。共 **102 组普通事务配对观察**、十个配置（基线 12 行，九个控制项各 10 行），不是随机或验收计数。

| 配置 | 实测生效效果（除下述原始 API 区别外，双方一致） | 原始差异记录数 |
| --- | --- | ---: |
| baseline | Access On，limit 524288；检查 plain/HTML/XML 及带参数 plain，排除 JSON/缺失 MIME；524288 字节完整保留，524289 截为 524288 | 3 |
| access-off | 最终 Off；无可见检查体 | 17 |
| access-final-on | Off 后 On 恢复基线检查 | 3 |
| limit-partial | limit 8；选中体截为 8；恰好 8 字节保留 | 3 |
| limit-final | 8 后 12，最终 12 生效 | 3 |
| mime-add-json | 追加 MIME 开启 JSON，未丢失原文本类型 | 2 |
| mime-clear | 本批输入不再检查 | 19 |
| mime-clear-add | Clear 后添加 text/plain，原生仍不检查，Rust 遵循已有行为 | 10 |
| response-reject | limit 8 + Reject：选中的超长体即时返回 403，保留视图为零 | 9 |
| action-final-partial | Reject 后 ProcessPartial：无即时干预，选中体截断 | 3 |

所有阶段返回布尔值均 true，出站异常分数均 `0`，这些普通输入没有规则消息。这既不证明匹配覆盖，也不证明完整日志。响应 Reject 控制不是旧请求 Reject。所测生效设置没有确立新的生产遗漏。

**不得把下列 API 等同。** 原始差异均保留，不做规范化：

* 未检查/空体时，原生 `m_variableResponseBody.resolveFirst()` 为 absent；Rust `readback(RESPONSE_BODY)` 遵循已有后期读取契约返回 present-empty。基线三项差异是空 plain、被排除的 JSON、缺失 MIME。本探针不确立直接规则 selector 存在性或宏行为等价。
* 原生 `getResponseBodyLength()` 测量宿主缓冲，Rust 提交结果 `retained_len` 测量引擎检查视图。Access Off 时原生仍缓冲七个非空、MIME 选中的体，Rust 报零；只做 MIME clear 时原生缓冲全部九个非空体，Rust 报零。这是实际原始 API 区别，不表示规则检查这些字节。Rust `response_body()` 按契约仍保留借用原始输入，本探针没有输出该 getter。
* Clear 后 add 时原生缓冲保留字节，但 RESPONSE_BODY 仍 absent。保留这一既有实测行为，不凭文档假设“修正”。

剩余范围登记在 **CRS-BODY-EFFECTS-2912**（保持开放）：直接 selector/readback 等价性、宿主保留契约、未测请求限制/动作、流式分块顺序、模式交互、其他 MIME、完整日志、阻断规则效果。不得据此关闭整体配置效果 Gap，或宣称完成 §2.2。

## 检查与不可变证据

作业 `job-0000000000005044` 在上述代码版本成功完成，离线锁定、继承 flags。构建：release 示例及 C++ 客户端通过。测试：受影响 `early_response_headers` 90/90，含 §2.1 的 `phase1` 131/131；Python 解析器 3/3，实际客户端已知答案/故障执行及全部 102 组观察完成。Clippy：`cargo clippy --locked -p modsec --example crs_body_effects -- -D warnings` 通过。格式：`cargo +nightly fmt --all -- --check` 通过。覆盖率：`cargo llvm-cov --locked -p modsec --test early_response_headers --test phase1 --summary-only` 通过；有限套件总行覆盖 44.33%，不是全项目或验收覆盖率。

* 完整原始结果/检查压缩制品 `fd800d5b-6a5f-4294-9146-2bb735e493a4`，SHA-256 `2d0b99083584d634faa5c92e3eb976ca51e8db185becd421d49c82eb8d7f8298`。
* 检查日志制品 `115fdfe6-7311-4756-8519-aee7f2b5531f`。
* 无预热/共享 sccache 的干净基础镜像容器中，离线锁定 `cargo build --locked -p modsec --example crs_body_effects` 通过。首次离线尝试因基础镜像 Cargo 索引缺少 json-event-parser 失败；复制工作区现有 registry 缓存后重建，未联网、未复制 target。日志制品 `aa751582-b7d8-411e-ac07-58e61e6d64cb`，SHA-256 `67b5542b5dd85852c7458b70c2095568b51b8ad948f3d1e26107bf85dc1eaf7d`。

没有依赖或锁文件变更，§6.2 不引入新版本。没有新增/修改 Rust unsafe 或 FFI 契约。新安全客户端间接经过已有加载/求值路径，包括 `modsec::detector::{detect_sqli,detect_xss}`/C bridge 及安全 PCRE2 依赖调用；独立 Safety 审查需确定实际逐对象范围。不声称安全证明。C++ 观察客户端调用原版公开 API，不是生产引擎 FFI。不声称完整 workspace 测试，影响限于新示例和观察工具。早期 debug 探索未完成，不计入上述实测数量。
