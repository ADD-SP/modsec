# 普通请求头名称模式：完整字典上下文

任务 T-2598，公开 #1239 评论 7823180252；基线
6e371ff253010e67ac61b2b23f8cb6279dc41599。基准为未修改的 3.0.17，
仅使用内存中的公开接口；版本及发布包摘要见 version.txt。

## 复现与观察

仓库根目录执行：
`sh verification/header-name-final/reproduce.sh /tmp/header-name-final-check`。

新建 native.cpp 和 Rust header_name_final 示例分别加载完整规则一次，
复用规则集处理 15 个独立、带序号的 POST /greenhouse 空请求体事务。
检查五个阶段返回值；原版无干预，Rust 返回 Continue。D 表示回调投递，
R 表示保留记录，分别比较顺序和数据字节。final.conf 无 TX 重放；
replay.conf 增加两个相邻普通 TX 写入，第二个读取第一个累积值。
后续规则读取两个捕获和累积值。不能仅凭日志或重放推断最终捕获；
分组回归还单独检查 Rust TX 公开读回。

before-inputs.tsv 保存最初通过现有 header_garden/native 公开客户端
测量的七行缩减输入（GET /garden，无请求体）。before.native、
before.rust、replay.before.rust 保留其基线原始观察；replay.native
是新扩展 POST 基准流，不是七行基线。Content-Type 加 moss_rose:leaf、
fern_iris:seed 时，原版为 moss/rose，Rust 为 fern/iris。反序一致，
重复 moss 再次不同；空、单项、不匹配控制一致。去掉 Content-Type
则两个名称的差异消失。新 POST 客户端确认修复后的同标签结果。

final.native/final.rust、replay.native/replay.rust 保存新测量；
两配置各 15 行全部一致，共 30 个定向配对，不是随机计数。覆盖反序、
交错重复、多捕获对、单项、不匹配、重置、额外未选名称、首次扩容边界。
原有精选回归继续覆盖裸选、字面选、头值、响应和表单控制。

## 根因与修复边界

求值器从成功且带集合前缀的名称重建字典顺序。发布源码
src/anchored_set_variable.cc 的 resolveRegularExpression 先遍历完整字典，
再过滤并将选中值插入结果前端。未选中的 Content-Type 改变桶结构，
仅从成功名称重建并不等价。现有纯安全 Rust 集合策略未改动。

仅普通、正向、单一 REQUEST_HEADERS_NAMES 静态模式改为先投影完整物理
请求头字典，再映射回成对上下文和捕获。最终单值上下文及相邻 TX 重放
共用此索引；重复名称的名称操作符输入相同，各索引仅消费一次。
不改通用变量、共享集合、表单、TX 联合、链或 multiMatch。
无依赖、unsafe 契约或公开 API 变化。变化的 TX 生产值可能间接到达
既有 detector 包装、声明及 C 桥接；已通知 Driver 安排独立精确版本
§6.4 处理，普通测试不替代 Safety。

最初错误测试假设非法选择器会被拒绝，实测并非如此，未为该无关假设
改产品行为；现改为检查非法捕获操作符拒绝。正常/边界回归此前已通过。

局限：仅有限无害花园标签；未执行官方套件、安全或 detector 测试，
无外部流量、原始调用或插桩。不证明审计文件、调试文本、任意变换、
其他字典策略或排除/更新/动态选择器兼容。保留 #1239 重放和 #1243
表单控制，不将其声称为本次新实现。
