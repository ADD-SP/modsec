# 计数选择器的普通正则准入（T-2838）

## 设计与范围

基线：`f0f4cdafcf2447e3d4be0454cd8eaad6e0a6c284`。
生产代码及测试检查点：`67448a131d21fb960dfb8f6996001227701e7f84`。

已支持的计数选择器先解析基数，再转换为十进制字节，最后应用操作符。
集合族不应额外限制普通 `@rx`。本修改移除 RequestCount 编译器的该项限制，
保留其他操作符准入分支和不支持选择器的检查。已有请求头和 TX 正则计数
仅为对照，不是新增能力。计数仍然是计数，普通值投影不变。

RequestCount 求值器原来使用 `regex.is_match`，忽略运行期操作数展开和捕获。
现使用已有安全 `match_regex_operand`，持有转换后捕获主体的所有权，供普通
规则/链的捕获提交使用。正则范围不会比其主体活得更久。否定仍只在条件边界
应用一次。无新 API、依赖、锁文件变化、规则 ID 识别、插桩或外部流量。
T-2816 作者确认其 compile.rs 修改涉及目标更新辅助函数/分派，不涉及本准入块，
未发现具体重叠。

## 双端证据与永久回归

`inputs/original.conf` 原样复制自原始最小反例
`verification/appended-args-semantics/minimal/count-admission.conf`。
其他 30 个文件覆盖 ARGS/GET/POST 值和名称、字面量/正则成员选择器、
请求/响应头及其名称、请求标量、Cookie、文件计数、错误标志、GLOBAL、
RESOURCE、RULE 和已有 TX 计数对照。八个输入覆盖空/缺失成员、重复名称、
空值、大小写、解码和两位数计数。规则集在独立事务间复用，分别测试查询串
和表单模式。原反例覆盖阶段 1，变体在阶段 2 求值。操作符变体含正/负正则、
零/非零检查、捕获、已有数值/字符串对照，以及转换和动态展开的正则操作数。
无效正则的拒绝单独测试。

在代码检查点：**64 对文件、496 对事务、两对加载拒绝，范围内无差异**。
`after/` 保留原生运行期身份、加载结果、阶段返回、干预、回调消息、保留消息、
元数据、原生原因、TX 回读和关联检查。比较器检查成功加载、两个阶段继续执行、
无干预、按序回调/保留消息及 logdata、阶段/规则关联、严重度/标签、
TX count/last/walk/snap，以及不同事务身份的内部检查。不要求原生原因文本、
源码偏移或拒绝措辞相同。原生原因保留在原始文件中；不声称覆盖审计、持久化
存储、破坏性动作、全部宿主 API、任意链和 multiMatch。这些是确定性的作者夹具，
不是正式随机验证或独立结论。

```
OUT=/tmp/t2838-paired bash verification/regex-count-admission/reproduce.sh
python3 verification/regex-count-admission/compare.py /tmp/t2838-paired
cargo test -p modsec --test request_count --locked regex_count_admission
```

`reproduce.sh` 使用锁定的客户端依赖图和继承的 Cargo 设置，不替换 RUSTFLAGS。
普通 C++ API 客户端通过 pkg-config 链接 `/usr/local` v3.0.17。
`provenance.txt` 保留工具链、归档哈希、链接库哈希/组件和环境。
`/opt` 源码及 CRS 目录没有 Git 元数据，失败的 Git 查询原样保留，不能当作版本验证。
供应归档哈希及运行期接口用于核实附录 A 参照。未编辑参照源码或官方输入，未插桩。

集成测试重放全部 496 个事务，检查原生保留记录/元数据、TX 回读及 Rust 阶段结果。
另一测试检查无效正则拒绝，以及未改变的短语/全局正则准入限制。
比较器已知答案检查能拒绝修改的 logdata、事务关联、阶段错误和误接受无效模式。
初次探索捕获了真实的计数捕获缺失，原始结果为工件
`9959fb3b-e2cb-4811-b9f6-2534ee07dbef`。初次集成测试因新夹具把严重度写成 -1
而失败，原生实际为 0；现读取类型化严重度并与保留的原生输出比较，两个新测试通过。
未弱化已有断言或官方预期。

## 检查与局限

- 新增定向测试：2 通过、187 过滤，绑定上述代码检查点。
- 干净受影响构建：PASS，使用 `create_container(clean=true)`，无预热或共享 sccache。
  命令为 `cargo build -p modsec --locked --offline --config
  /tmp/t2838-vendor-config.toml`；使用锁定的本地 vendor 源，无网络。
  精确 Git 归档解压至空 `/tmp/t2838-clean`，未使用容器默认检出的旧基线。
  归档 SHA256：
  `32add9ac2c8a8dfaeca692b0247449b826026889b551b4dd8f4daa23ba34995c`。
  构建及环境日志工件：`012ac965-6776-4076-95e3-a8a1e07b0cd7`。
- 作业 `job-0000000000004932`：完整 request_count/lib/workspace、§2.1 示例、
  nightly 格式、受影响 all-target Clippy、新旧双端重放仍待结果，不能继承为通过。
- Gap `T2794-REGEX-COUNT-ADMISSION-001` 保持 OPEN，等待独立审查、合入及独立复验，
  作者不自行关闭。
- 探索中发现的已有 TX 计数捕获差异另记为 OPEN 的
  `T2838-TX-COUNT-CAPTURE-001`，最小原始证据见 `exploratory/`。
  包含无捕获的 TX 正则准入对照，但本 PR 不修复 TX 捕获。
  `@rxGlobal`/短语计数和未支持选择器族保持不变，不作兼容性声明。

## 依赖与 unsafe 影响清单

无依赖变化，不触发 §6.2 新版本准入。未改变项目 unsafe 块/函数/impl、ABI、FFI 契约、
原生源码、Send/Sync 约束或资源生命周期。修改的安全对象是 `compile::compile`
的 RequestCount 准入及 `evaluate::request_headers` 的 RequestCount 正则分派。
新增路径解析计数字节、展开操作数、调用已有安全 PCRE2 包装、持有主体并提交已有
TX 捕获/动作元数据。`regex::{Regex::captures, Regex::with_pattern}` 和
`evaluate::match_regex_operand` 不含项目 unsafe。

项目 unsafe 仅位于 detector.rs 和 geo.rs。计数检测器操作符仍拒绝；计数 GeoLookup
准入及执行不变。修改或新增路径不调用检测器 FFI、GEO 打开/查询/提取/释放，
不改变 GeoDatabase Send/Sync 不变量。因此未识别出受影响的项目 unsafe 对象。
第三方 PCRE2 仍通过已有安全包装使用，不增加项目 FFI 边界。独立审查须确认本影响
评估；普通测试不是安全证明。

## 发布基线协调

实际主线已推进至 `18cdda9eef2608c349c956f50ba6fffc28e1704b`（审计部分）。
在 `7e3d1cb6af98d534e313b96c960e8b98f7a08db8` 无冲突集成，
计数编译/求值器无冲突。拒绝计数操作符的诊断现提及新增支持的非全局正则类别。
必须检查新 head，不把基线作业结果悄悄替代为新 head 结果。
独立审查/复验和两个 OPEN Gap 的状态不变。

## 基线作业结果与次级目标更新局限

作业 `job-0000000000004932` 已完成：request_count、lib、workspace、§2.1 示例、
nightly fmt、Clippy 和新增双端套件全部通过。原始工件依次为：
`d75e9abd-583e-4e56-92f5-a8a623345cb5`、
`fc9d0afe-9de1-4b9c-9852-837f813a9d04`、
`780fe03e-06c0-42a6-bc15-e1b325c45472`、
`d7dfda9b-c1a5-4120-b579-0a53b7f1f307`、
`fca66580-74f0-46da-a4ad-78d0cd01b3ae`、
`b9f5950b-7020-43de-a291-1a256b729881`、
`cfbe531e-0f7a-4c7b-8472-d33deff7f379`。
整体作业为 FAILED，因为原有完整追加选择器重放仍有 12 个计数目标更新差异，
其他 36 对不变。移除操作符的较早拒绝后，暴露出另一个已有的 ByMsg 目标更新拒绝，
本次不修复。原输入未改，最小原始证据保留在 `exploratory/updated-count.*`，
OPEN 的 `T2838-COUNT-TARGET-UPDATE-001` 记录该不同根因。
完整失败日志为 `77297205-4f53-404a-bcf2-7162868639ad`。
这 12 项不兼容，没有从完整报告中静默排除；本 PR 只修复独立计数准入。

集成代码作业 `job-0000000000004934` 检查源码树
`15130cfe6926b2e3fc9f81401ff17eb3f6bec89e`（本次仅记录更新前的 `aa3592a1...`
及发布的 `a13159fb...` 相同），结果待定。集成后的干净锁定受影响构建 PASS：
`7ab596be-1a78-4971-9451-8e9f6895fe48`。原始精确源码归档加 crates/modsec
集成补丁 SHA256 为
`d79fcab329387d0fdcf2078a628d577f8633c4f9dce84144cf3e0543cf4cbd10`，
仍为同一干净容器、继承设置，无新依赖或 Safety 影响。

### 集成检查完成

作业 `job-0000000000004934` 已在 `aa3592a1abcf28be6d585e2615f6201b5ec0f47c`
完成：request_count **189 通过**、lib **331 通过**、workspace、§2.1 示例、
nightly fmt、受影响 all-target Clippy 和新增双端套件均 PASS。
原始工件依次为：
`a1654b66-f3bb-4fee-86b1-1a7085a57081`、
`04cfa5cc-0e2b-4ac2-a345-2e86bc317ad8`、
`4c8524ad-c9a3-41b9-928d-dc6acbf791a3`、
`ef8790b0-b1bb-41a2-9ef8-9b920ce422bb`、
`e67a375b-4ff4-46d1-97c2-1d8d885c3dc7`、
`631d0dd7-2916-4009-8a4c-11d956b6cbe0`、
`8befbcf5-d033-4018-a678-3ed4e667c1a7`。
整体 FAILED 仅因相同的 12 个已有计数目标更新差异；完整失败工件为
`3f3e2208-2821-4dd7-9eda-64a7b64333ab`，状态工件为
`056c8124-ede9-4cb9-8b2a-d42235e9ce26`。代码、配置、测试、夹具工具及输入
自受测版本后未变；后续只记录结果并保留探索反例。独立结论及全部 OPEN Gap
仍待处理。
