# 作者侧集成后配对实测

参与设计者 agent-4970；这是作者证据，不是独立审查、验证、安全证据或验收。
实际版本 c34f440365d0985e972fa221b14ee3a8c531d610；原始任务起点
b23289e6502afcd9ecd9aa56220e2dfe5964bd8d。

重新从未改变的源客户端构建两端。五份配置全部加载，60 个独立事务全部执行。
bare、prefix、mixed、literal、TX 各 12/12 有序公开规则消息相等，且各 12/12
连接/请求头/请求体返回均属成功类别。此投影零差异；官方规范化结果也与原 BEFORE
一致。bare 空键写 plum 后，缺失头、空头及最后一个头为空均能读取 plum。
重复顺序与头名大小写对照仍相等。Rust 的 Some("") 无官方公开 getter 对应；
官方可见性仅由后续规则推断。

compare-integration.py 的导入先打印原 BEFORE 的已知答案摘要（36 个动态差异、
24 个相等对照），不是当前结果。第二个摘要才是本次全 60 个相等；本次断言通过。
原始记录、比较 JSON、构建日志、版本和输入哈希均已保存。

从已验证制品 85398063-bd97-4f2c-8458-8d1e6495f997 恢复相同字节；旧临时目录
已不存在，不声称跨轮物理 inode 连续。本轮两端读取 /tmp/t2104-evidence 下同一份
实际规则与输入文件，前后哈希均核对。未改客户端、规则或输入。
干净临时源目录 /tmp/t2104-reproduction.sc30Ql/source 精确检出指定版本；仅在此
添加公开 Rust 客户端，使用独立 target 和 locked dev 构建。C++ 使用 pkg-config
modsecurity，运行时为未修改安装版 v3.0.17。构建与比较退出均为 0。
产品 /workspace 未修改，无提交。未运行或宣称产品测试、Clippy、格式或覆盖率。

复现：
```
bash t2104-evidence/reproduce.sh /workspace c34f440365d0985e972fa221b14ee3a8c531d610 integration
python3 t2104-evidence/compare-integration.py
```
本地仓库须含精确 SHA。脚本覆盖 native.raw.tsv 和 rust-integration.raw.tsv；
native-integration.raw.tsv 固定保存本次结果。历史 BEFORE/AFTER 保留，各自仅覆盖
所记版本。原制品及本次全部细节见英文对应说明、README 与 AFTER 文档。

范围仅固定普通水果标签、pass/log、本地合成事务；无流量、干预、插桩、测试套件、
安全研究或真实数据。每配置全新引擎，内部按序复用十二事务状态。原始 POST/GET、
头顺序及调用见输入与源文件。官方使用 processURI(uri,method,version) 和
m_rulesMessages；Rust 使用 Request 与 messages()，均公开接口。官方显式回环
连接参数与 Rust 默认连接上下文不同，规则不检查这些字段。官方 URI/加头返回及
加载计数无 Rust 对应；Rust 键 getter 无官方对应。只比较有序 ID/message/logdata
和阶段成功类别，不代表全部 API 一致。未比较完整 stderr/审计、后续阶段、过期、
其他存储或一般兼容性。比较投影无非确定字段；官方 stderr 保留合成随机 ID 与
本地路径，不将其伪配对为 Rust ID。只采集许可的非敏感版本、参数、哈希和路径，
不含完整环境、缓存、二进制或凭据。
