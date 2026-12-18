# 普通大小元数据生命周期对照（T-2692）

基线为 `fe6c832352647d388fe378bfca5f8def82a48df1`，T-2695 检出亦核实为同一版本。
参照为附录 A 的原版 v3.0.17，安装于 `/usr/local`；归档摘要、pkg-config 版本与运行库位置
见 `provenance.txt`，每例原始输出另含运行时版本。未插桩，未发送流量，未实际上传或保存
上传内容，仅向公开事务 API 提交内存中的惰性合成文本。

复现命令见同目录英文 README：运行 generate.py，编译既有 native.cpp，构建
files_metadata_probe，以 On、Off 顺序及文件名词法顺序处理每个 body；保存 CASE 标题，
运行 compare.py 与 `cargo test --locked -p modsec --test request_body_contracts multipart_file_sizes`。

native.txt、before.txt、before-count.txt、after.txt 保存原始观察。基线规则仅删除不支持的
combined count 行，完整加载失败另存。compare.py 核对 438 个用例/事务/规则/数据行，明确列出
三个既有物理名称差异，不宣称全面一致。各阶段 native 返回 1，Rust 为 Ok(Continue)，无阻断动作。
复用规则集，POST 后运行独立无数据 GET；永久测试另查幂等调用、错误、计数与数值规则。

修复范围为空组合大小与零字节文件的区别、阶段 1 空值、On/Off 完成和保留大小、重复普通键
选最新大小宏、计数加载及空文件名不发布大小。followup.rules 和两端输出记录后续 TX 回读。

target-order.rules 与两端输出披露另一个全值目标上下文/捕获/顺序问题，含其后续 TX 读值。
其基线输出来自已核实的 T-2695 检出，仅去掉不支持的计数行，见 target-order-baseline.rules。
此问题早于本修复且不受本修复影响；FILES-SIZES-TARGET-CONTEXT-001 保持开放。
FILES-SIZE-LIFECYCLE-001 和 FILES-SIZE-COUNT-001 待独立确认。未声明完整 multipart 文法、
filename-star、磁盘行为、CRS 执行或全面兼容。

安全清单：无新增依赖、unsafe 块/函数/实现、FFI 契约或间接受影响的 unsafe 对象。
仅处理安全的借用元数据、大小、标量、宏选择与计数加载。既有 FILES/名称回归保持不变。
