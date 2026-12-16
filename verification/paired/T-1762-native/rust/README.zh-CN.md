# T-1762 参与设计者的原生实测

本材料供作者配对对照使用，**不是独立复验，也未修改 Rust 实现或仓库文件**。只通过未修改的已安装 v3.0.17 公开 C++ API 处理本地合成果标签及 pass/log 动作，无插桩、网络交互或安全测试。传入连接 API 的字面地址只是元数据，不会建立连接。

## 复现与共享

在任务指定镜像的临时目录解包，执行 `bash run.sh`。编译命令为 `g++ -std=c++17 -Wall -Wextra native.cpp -o native $(pkg-config --cflags --libs modsecurity)`；每个配置执行 `./native rules/CASE.conf inputs.txt`。脚本重建相同夹具、分别记录编译和执行输出、断言结果及允许采集的环境信息。原路径为 `/tmp/t1762-native`。Rust 作者须读取**解包后的同一物理规则文件和输入文件**，自行保存 Rust 客户端源码及修改前后结果，不能重新抄写规则。

检查旧保护测试时的仓库版本为 `34b879e6d38ce3f68801d3778745a813649f2319`，不冒充 PR head 或已测试 Rust 版本。`protected_tx.conf` 的全部四行与此前 `dynamic_string_operands.rs` 的 TX 成员配置完全相同，含911029/911030编号。count 控制单独保存，不授权改变 count 语义。

每个配置只加载一次规则集，按 `inputs.txt` 的八行顺序分别创建新事务。先读取初态，再依次调用 `processConnection("127.0.0.1",12345,"127.0.0.1",8080)`、`processURI(uri,"GET","1.1")`（URI、方法、版本顺序）、请求头阶段和请求体阶段；不添加头或体，不调用干预 API。公开回调与保留消息集合记录编号、消息、数据的顺序；初始、头阶段后和体阶段后均读取 TX 值。18个配置均加载成功且解析错误为空，144个事务的四个处理调用均返回1；此返回值不能冒充 Rust 类型。

## 实测结果

详见逐例 `summary.tsv`、原始 `raw/*.txt` 和可执行断言结果 `assertions.txt`。

- 两链 value/name/literal/contains 配置在事务1、6、8设置 hit=quince，随后第二阶段读取并设置 readback=quince。contains 用 pearplum 包含 pear，能区别相等比较。
- 三链 value/name/literal 配置在事务2、7成功；最近的请求参数链节为 PeAr 变换后 pear，不是首链节 apple；名字为 ARGS:b 而非 ARGS:a。
- 三链 TX 前驱 value/name 配置在事务2、3、7成功；最近链节是 TX:fruit 的 PeAr 变换为 pear，或名字 TX:fruit。这两个配置不用 ARGS:b，因此事务3也成功。
- 四个 `_miss` 配置用 plum 或 ARGS:z 明确制造最终比较失败，均无 hit/readback，但后续190规则仍设置 observed=plum。
- 成功时保留消息顺序：头阶段100、190，体阶段100、190、200，消息/数据分别为 apple/apple-data、plum/plum-data、lime/lime-data。两个 TX 前驱配置没有首链节 logdata，故该数据为空。链子规则未单独产生保留消息。失败只保留190。原始回调结果也已保存。
- 原保护 TX 配置实际为 pear 与此前 GET 不相等，因此是**正常不匹配**而非成功；原生返回正常，fruit=pear，unexpected 始终不存在。Rust 替代断言必须同时断言正常完成且无意外写入。count 原生也正常不匹配，但不属于本次实现范围。
- 最小例 `minimal` 在事务8（a=pear）成功设置 hit，无第二阶段读取规则。
- 独立规则例中首条 ARGS 规则可在1、6、8匹配，但独立 TX 规则始终不写 later；无上下文例始终不写 hit。原生这里正常不匹配，但**不授权更改 Rust 已有独立规则 MissingVariable 或其他强类型错误**；应如实记录有限范围，不能宣称全部兼容。
- 所有新事务初始读取值均不存在。成功、失败、再次成功序列未泄漏旧事务的 hit/readback；重用的是规则集而非事务。

## 来源与局限

允许采集的环境信息在 `environment.txt`，包括编译器、库、构建特性、系统、locale 和相关路径。源码检查与指定发布归档比对487个 C/C++/语法/头文件，无差异或缺失；相关实现、许可证和变更记录另行比对并记录 Apache-2.0。归档 SHA256 为 f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50；pkg-config 与运行时均确认3.0.17。已检查本地公开发行变更记录中的公告标识，不声称覆盖最新远端公告。无新增 Rust 依赖或生产 FFI/unsafe；本原生材料不涉及 Rust 新版本年龄准入。

初次断言脚本错误地认为 TX 前驱配置事务3失败，纠正了“不读取 ARGS:b”的预期后全部144个断言重跑成功，未改变原生行为。诊断 grep 未找到 WITH_ 宏，采集脚本记录了实际 HAVE/构建特性。编译、运行、断言、来源检查分别成功；不声称执行过 Rust 构建、测试、Clippy 或格式检查。压缩包不含二进制，需从源码编译。

仅覆盖普通 TX **成员**字符串操作数（streq 的值/名字及一个 contains 例）。不覆盖 count/IP、数值操作、别名、请求计数、持久化或其他宏，不是完整兼容性或安全证明。实际 Rust 修改对 §6.4 unsafe 对象的间接可达性影响须由作者按真实差异评估，不能仅从原生测量推断。
