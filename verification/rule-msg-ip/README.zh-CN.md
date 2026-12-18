# IP 赋值中的有效规则消息（T2896）

基线为 `64959e3d4ecbd8db89079f006cc0b59e92613892`，实现提交
`fac0bb132`，检查点 `5e9efc17aa2e44bfd68ed81c20b19360dd901b89`。
经授权检出 T2884 并核对为 `f8ad1b77bf09c71dbd91f3227fae2976e87d600c`；
`prior-original-T2884.json` 保留当时原例结果，不冒充本轮基线实测。

## 设计与范围

普通 IP setvar 右侧原先没有当前规则字典，现复用已有赋值元数据解析器，
传入当前有效消息等元数据，采用原生运行时字符串边界。覆盖标量及 TX 模式
候选写入路径。上下文仅在调用期有效，不新增事务全局消息状态。
SecAction 不获得普通 SecRule 消息元数据；`}%` 的结束百分号不写入值；
赋值插入的字节不再次解析。生产逻辑不识别测试编号或预期值。
与 T2897 已协调，未修改其 TX 目标名称校验路径。

本次有界交付只改 **IP 右侧**；GLOBAL/SESSION/RESOURCE 扩展及 IP 目标语法
未改，也不声称已验证。直接回归覆盖动态消息、消息中缺失 TX、成员大小写、
无消息、链继承、TX 模式候选、SecAction、后续规则及新事务读取。
动作更新探针显示，事件消息更新不替换声明消息读回值（两端均保存 `old`）。
未知宏家族仍在加载期拒绝；右侧直接读取缺失 TX 返回强类型运行时错误，且不写 IP。

## 对照与未决项

`screened-original.json` 原样保存已筛选 `variable-RULE.json#7` 的 JSON 对象。
执行器读取安装目录的原例，不改上游输入或预期。另命名派生例仅添加读取规则。
两端原例均完成全部阶段，原消息及派生例状态读回均为 `message123`，不带 `%`。
这不表示调试流兼容、完整官方测试完成或满足阶段切换。

14 组本地对照中，13 组的限定状态码及保留消息一致；`single-pass` 暴露独立差异：
两端 IP 实际保存字面值 `%{TX.fruit}`，普通正则规则及 `literal-confirmed` 消息
证明这一点；之后 IP logdata 投影中，原生保留字面值，Rust 已有逻辑再次展开为
`pear`。另记 `REG-IP-LOGDATA-REEXPANSION-001`，未跳过或宣称修复；探针因此返回 **1**。
原始调试、错误日志、宿主观测及执行帧均保存，但探针对比器只比较可靠完成、
状态码及保留消息，不是全通道等价工具或随机生成器。

## 复现

与英文版相同，在仓库根目录执行：

```sh
CARGO_NET_OFFLINE=true cargo test -p modsec --test collection_state --locked --offline
CARGO_NET_OFFLINE=true cargo build -p modsec-reference-regression-replay --locked --offline
c++ -std=c++17 verification/modsecurity-regression/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/t2896-native
python3 -m unittest discover -s verification/rule-msg-ip -p 'test_*.py'
CARGO_NET_OFFLINE=true python3 verification/rule-msg-ip/reproduce.py /tmp/T2896-pairs
```

最后一条因独立 logdata 差异应返回 1。现有隔离执行器禁止套接字，使用本地普通
合成事务及一致 UTC 文件。4 项工具测试覆盖已知一致/不一致、状态码差异、进程/
阶段失败、观测缺失、原例不变。初始探针没有判定逻辑，原始运行仍保留。
初始 Rust 错误测试误以为未知家族能进入运行时；保留加载拒绝回归，并以缺失
受支持 TX 成员验证运行时错误，修复后重跑通过。

环境为未经修改的已安装 ModSecurity v3.0.17（pkg-config 及运行帧核对），源码包
SHA-256：`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`。
无原生补丁或插桩。Rust 1.100.1（2026-11-25），nightly Cargo 1.102.0
（2026-12-11）。编译/链接元数据及原始证据见英文版关联制品，继承 Cargo 配置。

## 检查与安全边界

受影响 collection_state 目标 127 项通过，含 7 项新测试；初始错误预期失败后修复
重跑，未删既有断言。干净容器 `25501268-80a9-4435-acda-3a8b00dc71ad` 中锁定离线
构建通过，无预热或共享 sccache；基线加逐字节一致的修改文件。首次离线缓存缺
json-event-parser，仅复制本地 registry 的索引/缓存/源码后重跑成功，无网络或删除
常规 target。工作区（含 §2.1）、Clippy、nightly 格式及适配器回归实际结果另记。

依赖及锁文件未改，无新 §6.2 版本准入。作者评估没有新增/修改项目 unsafe 对象；
间接路径为新 IP 值扩展方法到既有文本/元数据及借用请求变量解析，仅返回字节 Vec
和使用调用期引用。未改 FFI、时钟、PCRE2 或 Send/Sync 不变量；TX 模式正则沿用
既有生命周期。仍须独立 Safety 在发布 head 审核，不以本说明代替结论。
未测覆盖率，不声称最终覆盖率、兼容性或安全验收通过。

持久制品：`719ef917-a286-4cb3-8a13-b7fe931310af`，293140 字节，SHA-256
`fb9b517e93df041de901e3517c465a800c645311801ad5ca8c3131d501cf1b8e`；
含实际初始/中间/最终配对、完整输入、隔离帧/清单、版本/链接信息及构建测试尝试。
