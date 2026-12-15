# Native enrollment accounting probe (English)

This isolated C++17 conformance helper uses only the public C++ API from the
locally installed ModSecurity **v3.0.17**. Authority is the unmodified
v3.0.17 library and its public headers; it does not inspect the Rust engine.
The test configuration is embedded synthetic text only (including a marker,
a chained SecRule, and a SecAction). The empty configuration is also
loaded. No profile/corpus is loaded and no transaction, network traffic, file
input, or other side effect is used.

Run verification/native-enrollment-accounting/test.sh from any directory.
It builds with pkg-config modsecurity and checks the complete aggregate
output against a known answer. It reports only aggregate counts and five
effective settings; it never prints rule contents or individual IDs.

The expected count is based on unique retained non-marker rule objects and
their Rule::getPhase() values. Marker placements are counted separately
because the phase vectors can contain the same marker at multiple offsets;
vector position is not treated as the rule's effective phase. The load return
is the library's actual RulesSet::load result. This small synthetic case is
not a full parser, CRS, compatibility, or equivalence test.
The vector-offset versus effective-phase distinction is also illustrated in
public PR #711 comment #7752752619:
https://github.com/ADD-SP/modsec/pull/711#issuecomment-7752752619

# 原生规则登记统计探针（中文）

此隔离的 C++17 一致性辅助程序仅使用本机安装的 ModSecurity **v3.0.17**
公开 C++ API。依据是未经修改的 v3.0.17 库及其公开头文件；不检查 Rust
引擎。测试配置仅为内嵌合成文本（包含 marker、链式 SecRule 和
SecAction），并加载空配置。不加载完整配置文件或语料，不创建事务、不
发送网络流量、不读取文件输入，也无其他副作用。

可从任意目录运行 verification/native-enrollment-accounting/test.sh。
脚本使用 pkg-config modsecurity 构建，并将完整汇总输出与已知答案比较。
只输出汇总计数和五项生效设置；不会输出规则内容或单独规则 ID。

预期计数以唯一保留的非 marker 规则对象及其 Rule::getPhase() 值为依据。
marker placements 单独计数，因为 phase vector 可在多个偏移位置包含同一
marker；vector 位置不视为规则的有效 phase。加载返回值是库实际返回的
RulesSet::load 结果。此合成小例并非完整解析器、CRS、一致性或等价性测试。
vector 偏移与有效 phase 的区别亦见公开 PR #711 评论 #7752752619：
https://github.com/ADD-SP/modsec/pull/711#issuecomment-7752752619

