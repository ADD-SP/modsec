# 宿主字段来源（本地适配器 v2）

已安装的 CRS 快照**无法确定**缺失宿主字段的默认值。旧版
`tests/regression/requirements.txt` 固定 `ftw==1.3.0`，但依赖声明不等于
已安装实现，也不能证明 go-ftw 的序列化契约。`config.ini` 仅给出日志路径。
`CRS_Tests.py` 导入 `ftw` 并通过 `HttpUA` 构造标记流量；标记请求的头和
版本不能用作测试事务的默认值。我们不运行该测试宿主、Docker、钩子、
上游服务或外部流量，不修改任何官方源文件。

`wire_adapter.bind` 现在记录 `field_provenance`，即使已知输入的投影被暂缓：
存在状态、YAML 标签/节点种类及原始字节区间区分缺失、显式 null、空文本和
非空文本。成功绑定后，`local_value_origin` 区分精确的声明投影与显式本地值。
这些是来源记录，不是新增默认值。声明的头是有序公开 API 参数对，**不能证明**
有效 HTTP 线上头、自动添加的 Content-Length、消息分帧、编码或终止行为。
每个字段的 `upstream_serialization` 仍为 held。未知源控制字段仍拒绝执行；
新报告不授权不支持的输入。后端记录及预期协议保持不变。

在现有锁定的纯 Python ruamel.yaml 0.18.6 环境运行正常、边界及故障控制：

```sh
PYTHONPATH=verification/crs_offline /path/to/venv/bin/python \
  -m unittest discover -s verification/crs-source-reader -p 'test*.py' -v
```

没有新增依赖、引擎、Rust 公开 API 或直接 unsafe/FFI 变更。这些本地观察
不满足 §2.2，也不判断官方断言。完整上游响应生成、缺省字段/序列化、日志输出、
标记关联及跨测试持久化仍未解决。参见
`verification/gaps/CRS-HOST-PROVENANCE-2828.md` 及仍开放的
`CRS-HOST-MATERIALIZATION-001.md`。待合并的本地配置 #1349 既不是本工作的
前置依赖，也不是上游默认值的证据。
