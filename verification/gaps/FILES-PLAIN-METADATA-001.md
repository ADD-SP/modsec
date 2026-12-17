# FILES-PLAIN-METADATA-001 / 普通文本文件元数据

- Category / 类别: missing functionality / 功能缺失.
- Status / 状态: implementation pending independent verification / 实现待独立复验.
- Found on / 发现版本: e9ec6c860894045d3c6b35faa2c56e82604de12c.
- Task: T-2509.
- Scope / 范围: ordinary synthetic in-memory multipart text, basic field `fruit`,
  filename metadata `apricot.txt`, values `plum` and empty; pass/log and later
  metadata readback only. / 普通内存合成 multipart 文本、基本字段与文件名元数据，
  内容为 plum 或空，仅 pass/log 及后续元数据回读。
- Evidence / 证据: `verification/T2509/{native.cpp,native.out,native.stderr,provenance.txt,before.txt}`.
- Native / 原版: v3.0.17 matches FILES:fruit at phases 2 and 3 for both values;
  FILES_NAMES=fruit, FILES_SIZES=4/0; missing selector empty; no temporary files.
  / 两种内容均在阶段 2、3 匹配，名称为 fruit，大小为 4/0，缺失键为空，无临时文件。
- Rust before / 修复前: phase-2 metadata rule does not match; regression observes
  one pre-body message instead of two. / 阶段 2 元数据规则不匹配，仅有阶段 1 消息。
- Root cause / 根因: multipart parser records sizes but omits filename metadata;
  resolver only sees explicit host metadata; ordinary FILES macros were absent
  and size snapshots were not carried into later phases. / 解析器仅记录大小，未提供文件名，解析器仅见宿主元数据。
- Fix / 修复: borrowed parsed labels, scoped metadata macros, later size snapshots; independent confirmation pending / 借用标签、限定元数据宏及后续大小快照，待独立确认。
- Permanent regression / 永久回归:
  `request_body_contracts::multipart_file_metadata` (test module).
- Reproduce / 复现: see `verification/T2509/README.md`.
- Limits / 限制: no official cases, external traffic, extraction, saved uploads,
  paths, opaque data, persistence, or policy behavior tested; no instrumentation.
  More complex disposition syntax remains open. / 未测试官方用例、外部流量、提取、保存、
  路径、不透明数据、持久化及策略，无插桩；复杂 disposition 语法仍未验证。
