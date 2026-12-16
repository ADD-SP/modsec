# Exact author literal follow-up / 作者原文字节复测

Author source: commit 80a30c7734456c7970ee6ba0cd41d2c5e315a9c7,
crates/modsec/tests/global_unconditional_count.rs; preserved as author-test.rs.
original.conf is the first Engine.load string, presence.conf is the concat!
string, unescaped exactly. Inputs reproduce the literal Rust URI cases.

作者源码及配置字节均保留；两个配置分别来自第一个 load 和 concat!，
URI 输入逐项对应作者测试，不是原生引擎源码改动。

Run ./reproduce.sh. The client uses the unmodified public v3.0.17 C++ API.
The optional third argument enables host prepopulation corresponding to Rust's
GlobalCollection::set_for("fruit", literal-name, value). Only apple and pear
are cleared/reset between the three transactions. Native API requires both
"fruit" and rules.m_secWebAppId.m_value as compartments; this latter default
library-required collection key is passed unchanged (not a tested dimension).
No storage configuration or backend change is made. Source readback confirmed
the public overload and GLOBAL lookup signature; no instrumentation used.

执行 ./reproduce.sh。第三参数启用与 Rust 对应的宿主标签预置。原生公开
接口要求 fruit 与库默认集合键两个参数；后者原样传入，不是测试维度。
未配置存储、未替换后端、未插桩。每项仅清除/写入固定 apple 和 pear。

Observed original: two rules accepted, both marker/second messages retained.
Presence: four rules accepted; absent emits IDs 160111,160112; explicit empty
and populated emit 160111,160112,160115. Every URI and header return is 1.
Message DATA is empty because these exact author strings contain no logdata.
For decimal, copies, labels, numeric misses, and fresh rebind, see parent
fixtures and raw results. This supplement is native measurement, not Rust
execution or independent review. Original Rust source has assertions, not a
raw observable-output consumer; paired Rust consumer remains author's work.

原生接受且匹配情况与作者测试所列一致。原文字串未配置 logdata，所以
DATA 为空。十进制、复制、未命中、重绑定证据见上级配置/输出。此补充
仅为协作原生实测；Rust 原始输出消费者仍由实现作者负责。

initial-host-key-omission.raw preserves an adapter setup mistake: the native
host store initially omitted the default second compartment and could not
populate the GLOBAL value the rule reads. Corrected client and presence.raw
use the full public overload. This is not an observed engine discrepancy.

初始宿主写入缺少第二参数的失败适配记录单列保留，修正后数据见
presence.raw；不能把该初始设置误读为引擎差异。
