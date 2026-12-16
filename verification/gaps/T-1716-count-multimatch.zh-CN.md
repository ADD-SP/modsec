# 命名参数计数的有序 multiMatch 轮次

## 中文

- **状态：** 已实现并加入永久回归，且有本地配对观察；独立审查/验证尚待完成。本工作仅覆盖第一阶段限定能力，不代表完整兼容。
- **问题：** 对 `&ARGS_GET:<name>` / `&ARGS_POST:<name>` 的普通字符串比较，`multiMatch` 是否按序比较原始十进制计数及每个不同转换结果，并对每个成功的不同结果产生可观察规则效果？
- **v3.0.17 实测：** 提供的原生公开 API 运行加载 297 条规则（99 条初始化、主比较、下游读取各一组），执行四个独立的合成果名事务（`zero`、`single`、`duplicate`、`fresh-zero`）。矩阵覆盖 phase-1 GET 与 phase-2 POST 命名计数、0/1/2 计数、原值/中间值/最终值、命中/未命中、关闭 `multiMatch`、reset/`none`、不变转换轮次及重复的不同轮次。保留有序消息、`id`/`msg`/`data`、公开匹配描述、TX 回读和每个宿主阶段返回值。例如计数 `1` 经 `base64Encode -> lowercase` 后，中间值 `MQ==` 和最终值 `mq==` 均可命中；关闭 `multiMatch` 后，中间值不命中而最终值命中。`hexEncode -> hexEncode` 配合 `contains` 对 `1 -> 31 -> 3331` 产生三条主消息，下游 TX 计数为 3；重复的 lowercase 不变值仅产生一次效果。零值、重复参数、请求体处理前及新事务零值控制均有记录。原生观测复用参与设计者归档 `e21fac88-091e-4fe1-a01d-9283bc30cfa0`，未重新运行；归档仅含源码/夹具，原生夹具校验和已保留。
- **Rust 实测：** `rust/run.sh` 使用锁定依赖及 `RUSTFLAGS=-D warnings` 在独立 target 目录构建，再通过普通 Rust Engine API 加载同一份已提交物理 `rules.conf`、`inputs.tsv` 和 `keys.txt`。成功加载；每笔事务的六个宿主阶段均返回 `Continue`。`rust/check.py` 校验 99 条规则、四笔事务、三个累计快照，包括主/下游有序标签、TX 计数、重复效果、请求体前缺失及新事务零值。保存原始 Rust stdout/stderr 和检查器结果；Rust 回放不执行原生代码或二进制。
- **实现：** 编译器保留 keyed `ARGS_GET`/`ARGS_POST` 计数选择器，并仅允许这些普通参数计数目标使用 `multiMatch`；没有扩展到 headers、混合目标、其他集合或检测器。求值器按序检查计数转换轮次，对效果去重不变值，并仅对成功的不同普通字符串轮次重放可观察效果/消息。计数生成和事务输入顺序保持不变。新增回归区分原值/中间值/最终值、关闭 `multiMatch`、零值/多参数、phase-1 与 phase-2 可用时机、`none` 重置、不变轮次和三次真实重复效果。
- **复现：** 在仓库根目录，使用 Python 3 及锁定 Rust 工具链/依赖：
  ```sh
  verification/gaps/evidence/t1716-count-multimatch/rust/run.sh
  (cd verification/gaps/evidence/t1716-count-multimatch/native && python3 check.py)
  ```
  原生夹具源码、物理输入/规则、原始命令输出、允许的非敏感环境/配置、历史实测和校验和位于 `verification/gaps/evidence/t1716-count-multimatch/native/`。其中原生命令仅作来源记录，未重跑原生观测。Rust 程序、命令、构建/执行日志及原始观察位于 `.../rust/`。
- **局限：** 仅覆盖离线合成夹具中的普通命名 GET/POST 参数计数、普通字符串操作符及所列转换。原生侧不适用 Rust 强类型转换错误场景；未新增自定义转换或扩展。不证明其他计数族、headers、混合目标、检测器、规则链、夹具外转换/操作符、完整 v3.0.17 兼容性或生产安全。未修改生产 FFI/unsafe 代码，也未新增其可达性；未发现 §6.4 对象受影响。未更改依赖。原生材料为参与设计证据，非独立验证。
