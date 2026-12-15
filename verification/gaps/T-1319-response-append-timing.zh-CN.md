# T-1319：响应体附加与阶段时序的成对观测

状态：开放；保留已测差异，不作推测性修复。发现时 SHA：`1125de02c4b6d65e86f33724cf9d1c62f6306f19`。成对证据及复现命令见 [`verification/probes/paired-media/README.md`](../probes/paired-media/README.md)。本记录仅描述两个不同的公开 API 生命周期，不表示 Rust API 应修改调用方缓冲区。保留 `response_body_limit.rs` 既有断言及此前 MIME 选择记录。

## 观测范围

两端共用一个 `shared.conf`（SHA-256 `2d3588d7bf464daff5be883c56ea25f43f4aa886fa2bd6727e13310d087e34f8`）和 `inputs.tsv`（SHA-256 `f12e9b9415529e9969dde8595431f5d789afef5165c771a9528df1785121a1e4`），每端加载一次规则。两个配置分别由两端成对测量：配置列表 `text/plain`，以及空列表（仅省略该指令的同一规则文件）。每种配置均运行三个独立事务：5 字节上限的 `apple`/`text/plain`；6 字节的 `apples`/`text/plain`；6 字节的 `apples`/`application/json`。两个配置使用字节完全相同的输入文件。均为离线合成水果标签。两种配置均为 `SecResponseBodyAccess On`、上限 5、动作 `Reject`；配置列表版本含 `SecResponseBodyMimeType text/plain`，空列表版本省略该指令。两者均未使用 `SecResponseBodyMimeTypesClear`。

原版 v3.0.17 的 `appendResponseBody` 三例均返回成功。上限内保留 `apple`，已启用且类型匹配时，第 4、5 阶段均有 apple 标记。超限且类型匹配时，附加调用阶段产生 403 干预，原生 API 管理的响应体视图为空；之后各阶段仍返回成功，第 4 阶段的 apple(s) 规则标记缺失，但无条件 P4、P5 标记存在。超限且未配置的 `application/json` 不产生干预，原生保留视图为空，仅有无条件阶段标记。所有情况中原始调用方字节保持不变。空 MIME 列表时，原生 append 对两种超限媒体（包括 application/json）均产生 403 干预；配置 `text/plain` 时 application/json 没有附加干预。两种配置下 Rust 附加均成功，且阶段 4 均拒绝两种超限媒体。

Rust `Transaction::attach_response_body` 三例均成功，并且借用的原始字节保持可见且不变。上限内 text/plain 的第 4 阶段返回 `Continue`；两种超限响应均返回 `ResponseBodyRejected { status: 403 }`，不受 MIME 选择影响。拒绝时不执行第 4 阶段规则；第 5 阶段执行但看不到响应体（仅有无条件 P5 标记）。因此原生附加宿主方法在第 4 阶段前处理上限并更改 API 管理的保留视图；Rust 附加操作仅绑定数据，上限决定在显式执行第 4 阶段时发生。两者调用及生命周期不同。超限的普遍拒绝与现存 Rust `response_body_limit.rs`（包括未选中媒体类型）断言一致。未测试请求侧行为。单凭本组结果不支持通用产品改动。

## 证据

目录保存原生和 Rust 公共 API 客户端源码、同一配置和输入、双方原始 stdout/stderr、环境与依赖信息、初始替代配置输出、既有源/测试与 MIME 文档及校验和。原生运行由参与设计者执行，并非独立验证；Rust 运行是作者自测。原始输出分别记录附加、阶段 3、阶段 4、阶段 5 结果与标记及原始宿主字节。保留既有断言作为不同生命周期的竞争证据。状态在独立复核及 API 契约比较决定前保持开放。
