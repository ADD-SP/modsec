# VERIF-FACTORY-TRANSFORM-PREFIX-001

- 类别：验证故障
- 状态：开放；T-2759 普通执行客户端已绕开
- 发现版本：587472508f4783142e00953a382eb5bd740cf3c1
- 范围：仅 `modsec-unit-replay` 的 `factory-transform-*` 请求分支

`factory-transform-` 为 18 字节，但 `src/main.rs` 将 `fields[0][17..]` 传给工厂绑定解析器。
因此 `factory-transform-lowercase` 实际解析 `-lowercase`，落到通用基类并原样返回。
该分支历史结果不能视为请求的命名组件观测；不影响独立的 `transform-*` 分支或生产引擎。

在发现版本复现：

```sh
printf 'factory-transform-lowercase\t50656172\ntransform-lowercase\t50656172\n' |
  cargo run --locked --quiet -p modsec-unit-replay
# 实际两行：50656172、70656172；命名 lowercase 应为 70656172
```

T-2759 不修改共享桥接代码，五个窄范围具体名称使用 `transform-*`；原生观测来自未改的
原生客户端，绝不来自绑定模型。其他原始夹具全部 held。桥接修复和受影响历史证据的独立复验
为另行后续工作，此记录不关闭故障。
