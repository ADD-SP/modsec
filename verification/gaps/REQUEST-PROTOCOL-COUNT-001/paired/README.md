# REQUEST_PROTOCOL count: participating-team paired evidence

## English
This is measured participating Engineering design evidence, **not independent verification**, for #1006 exact head `6880ef2887ac63dacc1d51591a9f59a5f4da00fe`, compared with its actual task base `918088f8155815271e8245f2bfa8baea46caadc1`. Primary and both temporary detached clone HEADs were checked (verified-heads.txt). Additional T2010 was separately checked at `4289a12414ade7911430f1d7a784853d9c30467e`. The full public #992 discussion was read through next_offset=null; comment 7790798107 is retained verbatim in original-public-comment.md. Its original ID204399 positive is reproduced exactly. The separate ID204398 negative changes only count 1→0 and ID; it is a separate physical file.

Both Rust source-built public clients and the source-built installed unmodified v3.0.17 C++ public client read exactly the same physical manifest, rules and cases files. Native was executed separately before and after; semantic native records are identical. Native load returns 1,1,17,15 for positive, negative, phases and values: these are accepted/nonnegative counts, **not error counts**. Parser errors are empty on success. Four malformed colon/dot keyed count/non-count configurations return -1 with errors in native, and reject in both Rust revisions. Actual tx.m_rulesMessages are recorded; phase integers are not treated as matches. No instrumentation, interventions, network, real policies, unsafe tests or product edits were used. Temporary example code is a public API consumer, not a test-suite runner.

Results:
- Before Rust rejects positive, negative and phase-count files as Unsupported. Ordinary value controls load before/after. After all four valid files load.
- Six explicit-version transactions (1.0,1.1,2.0,0.9,empty string, fresh repeated 1.0) have **120 identical ordered ID/message/data triples** across the four accepted configurations. Original positive emits 204399/data ASCII 1 for HEAD /fruit/quince?label=yellow version1.0; separate negative emits none. All @eq2 candidates remain absent. Count/value rules cover phases1/2/5; TX readbacks and later-phase witnesses precede replacement in phases2/5. Known-answer method/URI/query/version predicates check argument order. Empty version is distinct from absent: processURI(uri,method,"") and Rust with_protocol(b"") both yield HTTP/ and count1.
- **Measured absence difference, NOT a parity pass:** native fresh transaction with no processURI call still matches count1, ordinary protocol regex emits empty data, and TX witnesses retain1. Rust with empty method/URI and no with_protocol has None readback, matches count0 and no ordinary-value regex. Positive messages native1/Rust0; negative native0/Rust1; phases native11/Rust3; values native3/Rust0. This uses representable public lifecycle states, not an actual identical initialized request: native has no URI initialization while Rust has explicit empty method/URI. It must not be generalized to requests initialized via processURI or hidden null arguments. All method/URI/query controls remain nonmatching in that absent transaction. Native URI return is explicitly NOT_CALLED, never a fabricated return code.
- Rust &REQUEST_PROTOCOL host readback reports UnsupportedSelector even after, separately from rule count syntax acceptance; REQUEST_PROTOCOL and TX readbacks are retained at fresh/after1/after2/after5. Public host APIs are not assumed identical.

Raw stderr includes native's original server-log observations with nondeterministic timestamps/IDs. comparator ignores native-generated identity/timestamps, keeps manifest + transaction index/name and original ordered ID/message/data bytes (hex). ordered.json retains phase returns/readbacks separately, without equating native integers to Rust enums. Absence differences remain printed in comparison.txt; scoped assertions deliberately exclude only that explicitly labeled differing transaction, not erase it. Original raw logs remain intact.

Reproduce using two clean disposable detached clones at verified revisions:
```
git clone --shared --no-checkout /path/to/task-history /tmp/protocol-before
git -C /tmp/protocol-before checkout --detach 918088f8155815271e8245f2bfa8baea46caadc1
git clone --shared --no-checkout /path/to/task-history /tmp/protocol-after
git -C /tmp/protocol-after checkout --detach 6880ef2887ac63dacc1d51591a9f59a5f4da00fe
bash /path/to/evidence/reproduce.sh /tmp/protocol-before /tmp/protocol-after
```
The script builds `c++ -std=c++17 client.cpp $(pkg-config --cflags --libs modsecurity)` and separately `cargo build --locked -p modsec --example protocol_pair`, then executes both sources against the common fixture root. No archived binary is needed. Requires Appendix-A installed native and normal locked Cargo dependency availability; requests themselves are offline/no sockets. Versions and archive hash are allowlisted in results/versions.txt; Cargo locks included. No environment/cache/credentials dump. Builds dev profile, no special Rust flags. Native build and each Rust build passed separately; executable runs and scoped comparator passed, with absence difference explicitly retained. No cargo tests, Clippy, formatter, workspace suite, FFI safety, audit-sink, concurrency or broad compatibility claims. No independent acceptance claim.

## 中文
本材料是参与实现团队的设计实测，**不是独立验证**。核实了任务基线、PR 精确提交和两个临时 detached 克隆的 HEAD；读取并保留 #992 评论7790798107全文。两端从源码编译，读取同一物理规则与事务文件，原版 v3.0.17 前后分别运行，未插桩、未调用干预接口、无网络流量、无生产代码改动。

修复前 Rust 拒绝协议计数；修复后加载成功。六个显式版本事务在四份合法配置中共有120条有序规则ID/消息/数据完全相同，包括原始正例204399、独立负例204398、阶段1/2/5、错误计数2、普通值、TX及跨阶段读回、重复新事务。显式空版本两端都为 HTTP/、计数1。四种带冒号/点的错误选择器两端均拒绝。原版加载返回非负表示成功，成功时解析错误为空。

**缺省协议的可表示生命周期状态存在实测差异，不能标为兼容：**原版不调用processURI时仍计数1、普通值匹配空串；Rust未设置协议时读回None、计数0且普通值不匹配。原版未初始化URI，Rust显式空方法/URI，因此这是公开生命周期状态对照，不能推广到相同已初始化请求。完整差异保留在原始输出及comparison.txt中，比较器只对六个显式版本作一致性断言。Rust主机读回 &REQUEST_PROTOCOL 仍不支持，和规则计数语法分开记录。

复现命令如上；归档仅含源码、夹具、锁文件、允许的版本与构建记录、原始输出及比较结果，无二进制或私有环境。范围有限，不声称全面兼容，也不替代独立审查、测试或验收。
