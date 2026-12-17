# Producer readback follow-up / 生产者回读补证

## English

Tested product revision: 48b44774aef0f1057006b570f709b987e0cad917.
This supplement addresses public #1260 comments 7824939404/7824778574:
the selector is **ARGS:pot**, while the physical query key is **PoT**.
It is not a same-spelling selector/key control. No product change was needed.

`rules.txt` is the complete shared rule input. MODE is replaced with log or
nolog. A successful ordinary Contains producer stores MATCHED_VAR_NAME in
TX.label. Two later ordinary Streq rules discriminate physical `ARGS:PoT`
from selector `ARGS:pot`; SecAction logs the stored value independently of the
producer's logging setting. Rust also reads TX.label through public tx_get.
The lowercase control chooses the selector branch; the nonmatching garden
value stores nothing. All six fresh transactions return Continue/no native
intervention. Native and Rust agree in every case. Thus the physical spelling
is actually stored and becomes the later ordinary TX operand on this head;
it is not only producer logdata. No claim about opaque consumers or Safety
clearance follows from these ordinary observations.

Fresh clients: native.cpp and crates/modsec/examples/ordinary_key_producer.rs.
Raw results: native.out, rust.out. Native unmodified runtime and pkg-config
both report 3.0.17; same released library/configuration as the parent evidence.
Inherited locked Cargo configuration; no dependencies changed. Standard Host
header garden.test in native; in-memory synthetic garden URI in both clients.
No external requests, raw/opaque consumer calls, instrumentation or broad tests.

Commands from repository root:
```
c++ verification/ordinary-key-spelling/producer/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2616-producer-native
/tmp/t2616-producer-native
cargo run -p modsec --example ordinary_key_producer --locked
cargo test -p modsec --test message_logging --locked ordinary_key_spelling::physical_key_is_stored_and_read_back_with_or_without_producer_logging -- --exact
```

## 中文

产品被测版本为上列完整 SHA。本补证使用选择器 ARGS:pot 与物理键 PoT，
并非相同拼写对照。完整共用规则见 rules.txt，分别替换 log/nolog。
生产者将 MATCHED_VAR_NAME 写入 TX.label；后续两个普通 Streq 规则区分
物理拼写与选择器拼写，独立动作输出回读值，Rust 另经公开 tx_get 读取。
两端六例完全一致：混合大小写写入 ARGS:PoT，小写对照写入 ARGS:pot，
不命中不写入。生产者关闭日志也不影响结果，无需产品修复。
证据证明实际存储与后续普通 TX 操作数，不仅是日志文本；不构成不透明
消费者行为或安全放行结论。仅内存花园文本、普通 pass/log、原版 3.0.17，
无外部请求、插桩、广泛测试或不透明消费者调用。源代码、原始输出与命令如上。
