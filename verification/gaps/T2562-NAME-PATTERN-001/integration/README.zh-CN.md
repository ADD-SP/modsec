# 集成候选与捕获对照

父记录：T2562-NAME-PATTERN-001；PR #1234。这是同一独立名字模式候选投影
的新增观测，不关闭通用模式、链、TX 或请求头差距。

## 基线和协调

真实合并基线为 c36e0e3a7d6680c9916d214c05e79e151212fe69。
合并检查点 02cbdb361d4eb239df44134663e0632d4ed53f0d 同时保留主线的
MULTIPART_NAME 裸集合投影与本 PR 的组合/表单斜杠选择器。
其余主线更改是基线，不是 #1234 新增实现。

全新普通集成对照仅使用公开 API、本地合成请求、pass/log 和未经修改的
已安装 ModSecurity 3.0.17。依次组合请求头模式捕获、终端字面查询捕获、
组合/表单名字模式捕获和 multipart 裸名字投影。同一规则集再处理全新空事务。
共享 request_count 二进制断言观察器消息顺序、保留消息顺序、计数、字面名字
回读、捕获回读及事务隔离。

## 实际失败与有限修复

在合并检查点加新测试上，表单和 multipart 两例均失败：请求体阶段后
公开 TX.1 是 garden_rose，而原版是 garden_lily。原始失败保存在
artifact 63f1a88f-979c-476f-834c-b82a494934e4。
原版原始输出为 form.native.txt 和 multipart.native.txt。
最小输入为 minimal.conf、空查询、URL 编码 POST 请求体
garden_rose=4&garden_lily=5&garden_rose=6；原版结果保留在 minimal.native.txt。

根因：单一匹配名字上下文已投影到最后字典分组，但捕获范围和主体仍来自首个
物理候选。修复为独立组合/表单名字模式保留每个候选的捕获对，并以同一投影
索引选择。复数物理出现顺序不变；不扩大现有裸名字捕获、GET 模式、链调度、
multiMatch、目标更新或请求头语义。通用兼容性仍未关闭；需要独立复验与当前
head 的间接 §6.4 评估。

## 复现

从仓库根目录运行：

    python3 verification/gaps/T2562-NAME-PATTERN-001/integration/reproduce.py
    cargo test --locked -p modsec --test request_count name_pattern_integration -- --nocapture --test-threads=1

Python 客户端原样编译父目录 native.cpp，仅重新生成这些新增原版输出。
原版 pkg-config/运行时版本为 3.0.17；没有插桩、外部流量、官方测试或历史输入。
Rust 测试直接使用公开 API，不是生产包装器。最终检查点的构建、测试、格式、
Clippy 证据另在 PR 发布。没有新增依赖或 unsafe 源码。捕获间接使用现有安全
PCRE2 适配器；普通测试不能替代 §6.4。

本地开发编译错误仅涉及测试回读类型和字段；后续把缺失 Option 断言修正为
公开 API 的存在但为空集合。它们都不是原版行为结论。
