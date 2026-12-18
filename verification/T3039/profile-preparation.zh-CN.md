# T-3039：附录 A 离线宿主配置准备

状态：仅为准备阶段证据，**不代表** CRS 成功加载或兼容性结论。

## 来源与完整性

参照目录为 `/opt/crs-reference`。运行 `python3 /opt/crs-reference/verify.py` 得到：`Verified 1426 reference files. No suite execution or compatibility claim.` 其运行时/头文件证据为 v3.0.17，库路径为 `/usr/local/lib/libmodsecurity.so.3`。`profile.json` 标明 CRS 4.31.0、提交 `af4996c059bb1bdfc269f685b5c816d33027f242`、归档 SHA-256 `e3e97e79466a68fac2648ed9058c8780bc87be28b084322fa53886ffd5567ce0`、go-ftw 2.3.0、Albedo 0.3.0 及固定宿主镜像。完整清单校验了 1426 个文件。解包源码的 `.git` 来源无法仅凭清单证明；现有来源证据是归档与 profile 哈希。

## 宿主有效配置与顺序观察

记录的 nginx 配置启用 ModSecurity，并将 `/etc/modsecurity.d/setup.conf` 指定为规则文件。`oracle-load.txt` 记录 872 条本地规则，inline/remote 均为零。提供的宿主 `setup.conf` 不是启动后最终生效内容的完整副本：它依赖入口处理阶段复制/安装的文件及启动时配置的规则。宿主源文件 `modsecurity.conf` 明确写有 `SecRuleEngine DetectionOnly`。该字面指令优先；`BLOCKING_PARANOIA=4` 是 CRS 事务偏执级别阈值，不是把 ModSecurity 引擎改成 `On` 的指令。

按入口脚本文件的顺序，相关启动步骤为模板处理（20）、配置复制（90）、插件启用（94）、CRS setup 修改（95）；随后 nginx 读取 `setup.conf`。CRS 加载拓扑为基础 ModSecurity 配置、override、CRS setup、插件 config/before 文件、CRS 规则、插件 after 文件。必须从固定镜像安装后的配置取得精确有效顺序和展开内容，方可声称可复现；本报告不会虚构缺失的 include 文件。

本次没有执行 `95-configure-rules.sh`。其跟踪文件 `configure-rules.v4.conf` 将 `BLOCKING_PARANOIA=4` 应用于 CRS 规则 900000，并从环境设置其他 CRS 变量。该脚本还可能改写 `SecDefaultAction`、替换 `MODSEC_TAG` 并追加测试标记规则 999999。因此，未修改的 `crs-setup.conf` 并非最终生效配置。这里只读取 `host/entrypoint.d/`，未执行其中脚本。

## 尚未解决的输入 / 下一实现门槛

profile 记录了许多环境值，但不足以证明进程启动时实际提供了哪些变量、哪些变量被模板替换，以及插件/模板源文件展开后的精确内容。本准备步骤尚未重建启动期修改（包括规则替换和标记规则）及最终 include 图。不得将缺失变量视为空值、根据 CRS blocking paranoia 推断引擎模式，或在映射剩余输入并取得真实加载回执前宣称 CRS profile 已成功加载。`oracle-load.txt` 只有汇总加载数量，没有首次拒绝原因。调用两个公开客户端并获取首次真实加载拒绝仍待完成。

## 命令与结果

- `python3 /opt/crs-reference/verify.py`：参照完整性检查通过（1426 个文件），并确认本地原版 v3.0.17 运行时；这不是规则集加载。
- 只读检查 `profile.json`、`SHA256SUMS`、`host/oracle-{version,link,load,nginx}.txt`、`host/entrypoint.d/{90-copy-modsecurity-config.sh,95-configure-rules.sh,configure-rules.v4.conf}`、`host/modsecurity/{modsecurity.conf,modsecurity-override.conf,crs-setup.conf,setup.conf}`：确认以上记录。
- 未执行任意脚本、未访问远程、未做 producer 转换或发送流量。没有声称 native/Rust CRS 加载 KAT 通过。

unsafe/FFI 影响：无。变更范围：仅证据文档，未修改引擎或客户端代码。
