# 普通表单参数来源优先级

对于普通 `application/x-www-form-urlencoded` 参数，显式提供的宿主表单来源优先于原始请求正文解析。是否提供以 `Option` 表示：`Some(&[])` 表示宿主有意提供空集合并禁止解析正文；`None` 才允许按常规解析原始正文。此规则一致适用于 phase 2 及后续阶段、规则目标和宏中的 `ARGS`/`ARGS_POST`，以及宿主可见的聚合请求变量读取。查询参数仍是独立来源，并与选定表单来源合并。旧式宿主参数输入保留既有优先级。原始正文读取仍返回原始请求字节；来源仲裁不会改写或替换原始数据 API。重复值及来源顺序予以保留，空值与缺失键不同。各事务的解析状态相互隔离。

公开 Rust 回归 `aggregate_args_readback_includes_authoritative_host_form_even_when_empty` 检查非空和显式空宿主表单的聚合读取。未修改的本机 ModSecurity v3.0.17 查询/原始正文对照、输入、源码、命令、结果和局限作为源码证据保存在 `verification/gaps/T1835-form-source-control/`。该原版对照不验证仅 Rust 支持的宿主覆盖输入。记录了原版实测的重复值读取顺序，不应将其概括为线缆顺序。该比较仅为合成离线测试，不构成广泛兼容性结论。

宿主聚合读取对每个选定来源只合并一次：显式查询参数在前，随后是权威表单来源。因此，显式空表单来源不会使 `ARGS` 或 `ARGS_NAMES` 中的查询项重复。回归 `aggregate_readback_composes_explicit_query_and_empty_form_once` 使用字节标签 `fruit=pear` 和 `berry=lime`，检查重复读取 `ARGS` 的稳定性及对应名称；URI 中的已解析查询刻意不同。本行为属于 Rust 宿主 API，不声称与原生宿主 API 等价。修复仅影响聚合投影，不改来源选择或解析。原始失败及控制记录见 `verification/gaps/EXPLICIT-ARGS-READBACK-001.md`。
