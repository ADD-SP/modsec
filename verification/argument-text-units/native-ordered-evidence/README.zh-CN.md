# 原生有序独立默认转换：真实测量

T-1691 参与设计证据，2026-12-16，OrderedDefaultSemantics。仅原生测量，不是 Rust 独立验证或批准。未修改仓库及上游源码。包中无二进制或构建树。

## 临时目录复现

解压进入 `ordered-default-native`，执行 `./environment.sh`、`./run.sh`、`python3 summarize.py`。需要提供的本地 `/opt/modsecurity-3.0.17`、`/usr/local` 安装、C++17、pkg-config、Python 3。运行器临时编译至 `/tmp`，结束后删除。输入顺序见 `run.sh`，实际命令和状态见 `raw/*.command`、`raw/*.status`。主问题等价命令：

```sh
c++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/native-ordered-default
/tmp/native-ordered-default PEAR '/fruit?fruit=PEAR' \
 fixtures/on.conf fixtures/before.conf fixtures/default.conf fixtures/after.conf
```

每个参数读取自己的物理文件，逐一调用同一个公开 RulesSet::load(text,path)。仅 inline-middle/concatenated-first 为合并对照，字节等于有关独立夹具顺序相连。每次成功加载后读回 mode、保留规则及来源。事务调用连接、processURI(uri,method,"1.1")、请求头接口，再通过 rule_message.h 读取公开 tx.m_rulesMessages 的 ID、来源、阶段、message、data、reference、match。无插桩、配置回调或接收器；保留原生正常 stderr 后备诊断。

## 实际观察

observations.tsv 共 25 例，raw/ 保存完整未规范化输出及状态。23 个成功配置均复用规则集创建三个新事务：选择输入、PLUM 未命中、再次选择输入，共 69 个。连接/URI/请求头均返回 1。PLUM 全部零消息，新事务均重复首次标记顺序。加载失败不创建事务。

- 独立仅默认文件接受返回 0，不增加规则。On/before/default/after 返回 0,4,0,4。PEAR 命中小写 **1100,1102,1200,1202**，不命中大写对照，保留逐文件来源。默认放在首/中/尾结果相同：影响此前和此后分别加载的规则，不只是后续来源继承。
- 无默认返回 0,4,4，命中大写 **1101,1103,1201,1203**。两个合并对照命中小写但仅一个合并来源，不能单独证明逐次加载语义。
- 默认 lowercase 加显式 trim，填充 ` PEAR ` 和 `/fruit?fruit=%20PEAR%20`：命中 **1300,1302**，data=pear，公开 reference 为 t:lowercase,t:trim。trim 来源先加载也相同。无默认仅 trim 命中大写 **1301,1303**，data=PEAR；仅 lowercase 无 trim 时填充输入均不命中。
- 默认 trim 加显式 lowercase：**1400,1402**，reference=t:trim,t:lowercase。默认 lowercase 加显式 trim/lowercase：**1500,1502**，reference=t:lowercase,t:trim,t:lowercase；显式 lowercase/trim：**1600,1602**，reference=t:lowercase,t:lowercase,t:trim。默认 lowercase/trim 和 trim/lowercase 均命中 **1100,1102**，保留对应 reference 顺序。这些输入两种转换可交换，相同命中本身不区分顺序。
- 显式 t:none 取消继承 lowercase：大写 **1701,1703**，data=PEAR，无转换 reference。仅原生对照，不要求扩大 Rust 契约。
- 缺失/空 fruit 参数仅 METHOD **1100,1200**；PeAr 与 PEAR 命中相同小写标记。
- 首次显式 mode 优先：On 再 Off 保持 1/On，命中 **1200,1202**；Off 再 On 保持 0/Off，不命中。未配置 DetectionOnly 或运行检测模式事务。失败合并加载的 mode=3 是成功合并前未设置状态。
- **有界限制：**同文件重复 phase-1 默认拒绝 -1，保留来源错误；同文件分两次加载接受 0,0，reference=t:lowercase,t:lowercase。因此 Rust 整个候选仅一个默认的类型化拒绝必须说明为限制，不能宣称原生跨调用也拒绝。未知 t:fruitUnknown 拒绝 -1，保留来源解析错误；不将原生字符串声称为 Rust 类型化错误。

## 环境及局限

environment.txt 保存官方包预期 SHA-256 f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50、安装库散列、运行时/pkg-config 3.0.17、编译器、configure 参数、组件摘要。抽样相关源码及安装头与包字节相同。历史 configure 标签 v3.0.16-70-g19257539 与运行时 v3.0.17 均原样保留。未重建或证明整个构建来源。

离线许可证/来源/公告元数据检查使用固定包、Apache-2.0 LICENSE、SECURITY.md、官方 CHANGES 已修复公告 ID。未联网检查新公告，未复现漏洞，不是全面当前审计。无 Rust 依赖变更；未运行可选 cargo audit/deny。仅收集限定非敏感路径、版本、构建设置，不收集完整环境、缓存或凭据。

仅本地离线水果合成输入，带空格方法是直接 API 输入，不代表真实 HTTP 方法有效性。无网络/线上交互、检测配置、干预配置或读回、body 阶段、processLogging/审计阶段、攻击、漏洞测试或插桩。请求头后读消息；后备日志随机 ID 保持原样，TSV 仅提取有序规则 ID，不规范化事务。未证明任意可变策略、include/chain/其他阶段、通用默认组合、Rust 不可变发布、类型化错误或前后结果。作者负责这些运行、独立锁定 target、永久回归、双语功能文档及 §5.5。此处未改项目 unsafe/FFI 封装，作者仍须判断间接 §6.4 影响。
