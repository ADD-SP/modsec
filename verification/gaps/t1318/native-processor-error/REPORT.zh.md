# T-1369 原版变量实测（参与设计，不是独立审查）

## 范围与版本
在一次性 scratch 中使用未修改的已安装 ModSecurity v3.0.17 公开 API；无仓库修改、插桩、网络交互、响应阶段或连接建立。仅合成的离线 POST /fruit HTTP/1.1，头顺序固定 Content-Type: application/json、Content-Length；仅阶段1、2、5。selected.conf 与 unselected.conf 仅差显式 JSON 处理器选择。本报告不含实现或 Rust 复验，后者由作者负责。

原始 verification/gaps/t1318/common.conf 完整复制，5779字节，SHA256 a7ef0533a39258a72c336882688039e1b2619bb24d1e52f8ed586dc732621bc7；只调用一次加载，无事务，结果 LOAD 36 接受。源码检出 392ac85b67cf6a7c796728b0ee175a549020d0f5。最小插值文件 minimal-load.conf 也接受（LOAD 1）。

## 结果
PMSG=REQBODY_PROCESSOR_ERROR_MSG，BMSG=REQBODY_ERROR_MSG，PE=REQBODY_PROCESSOR_ERROR，BE=REQBODY_ERROR。

八个全新事务在初始及阶段1四值均为空。两个消息变量是一个空标量而非缺失：公开 AnchoredVariable.evaluate 返回数量1，规则 &REQBODY_PROCESSOR_ERROR_MSG 在三个阶段也均为1。

阶段2结果保持到阶段5：
* 显式 JSON，有效 {"fruit":"pear"}（16字节，限额16）或空体：PMSG/BMSG为空，PE/BE为0。
* 显式 JSON，普通不完整 {"fruit":：两个消息均为 JSON parsing error: parse error: premature EOF 加一个真实换行，PE/BE为1。
* 显式 JSON，有效 {"fruit":"banana"} 超过无文件限额16：PMSG为空，BMSG为 Request body excluding files is bigger than the maximum expected.，PE为空，BE为1。未发布 JSON 解析错误。
* 不选处理器的四种对照：两个消息均空，PE/BE均为0。

客户端在 processLogging 后遍历 tx.m_rulesMessages，保存 m_rule.m_ruleId、m_message、m_data。不完整 JSON 在阶段2/5保留非空插值 PMSG/BMSG，且直接变量 @rx . 匹配。不是根据状态或格式化回调推测。原始 stderr 后备日志完整保存；m_data 的真实换行不会被 std::quoted 转义；未规范化。

## 源码与复现
src/transaction.cc:694-766 在无文件限额策略下仅设置一般体错误/消息及 inbound 错误并跳过 JSON 解析；普通 JSON 解析错误设置两组消息/状态；成功/空体仅设置状态0。src/anchored_variable.cc:30-80 初始化空标量，具名变量 evaluate(vector) 返回一项；resolveFirst 对空值返回 null 是另一接口。内部标签 PROCESSOR_ERROR_MSG 不影响完整变量加载及插值。已安装 transaction/anchored_variable 头与源码一致。

交付为普通 UTF-8 JSON：相对文件名到精确文本的映射，无二进制或压缩归档。以 Python json.load、Path.write_text 恢复到新 scratch 目录后运行 sh reproduce.sh。脚本编译完整 client.cpp，加载一次 original-common.conf、加载 minimal-load.conf，运行两配置与四输入的组合，再执行 assertions.py。实际工作目录 /tmp/t1369-evidence。编译命令 g++ -std=c++17 client.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1369-native-client；单例 /tmp/t1369-native-client selected.conf incomplete.json。

编译、原版执行、断言分别通过。未运行 Rust build/test/Clippy/fmt（不属本次范围）。附件含源码摘录、环境/库哈希/版本/链接依赖、全部客户端配置输入、命令及完整原始结果。最终客户端仅增加释放 evaluate 返回值；未重跑原始加载，另外八例已以最终客户端重跑。早期根目录 config.h 不存在的探测已改为 src/config.h 并保留特性配置。

来源按指定 tarball 哈希及运行版本核对；本地 LICENSE 为 Apache-2.0；从发行 CHANGES 查看已公布修复公告标识，未复现公告内容。这不是当前完整公告审计。无新增依赖、生产原生链接、Rust 版本改动或生产 unsafe 修改。

## 应用及边界
禁止恢复无条件空串。须读取独立状态，在已支持处理器实际出错时发布消息；无文件限额对照证明不可静默别名为一般体错误消息。不同状态及解析参数仍在任务外。若当前 Rust 没有能产生该错误状态的受支持处理器，应明确记录限制，不能以空值对照暗示完整兼容。作者需保存本证据、原始两端加载、真正下一阻塞、永久回归和中英文文档。本结果是参与设计实测，不代替独立验收。仅测 JSON，未测 XML/multipart 等配置。
