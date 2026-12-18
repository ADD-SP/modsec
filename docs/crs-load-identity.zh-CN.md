# 固定 CRS 仅加载配置与身份证据

`verification/crs_offline/identity_manifest.py` 是显式启用的工具，记录固定的本地启动配置：显式设置 `SecRuleEngine On`、请求和响应正文访问为 `On`、请求正文限制为 `13107200`、无文件正文限制为 `131072`。生成配置按序包含已安装的推荐配置、CRS setup 示例及现有的 27 个规则文件；固定指令最后追加，避免被包含配置覆盖。它不会替换 `generated-load-profile.conf`。

运行：`python3 verification/crs_offline/identity_manifest.py /opt/owasp-crs-4.31.0 /etc/modsecurity/modsecurity.conf-recommended identity.json`。清单按顺序记录请求/解析路径、路径祖先、字节长度和 SHA-256，不包含文件内容。这些是外部文件身份，不证明解析器已接纳，也不证明原生引擎实际读取了文件。仅对独立捕获的原生回执进行比较；`verify_reads` 要求顺序及 SHA-256 等字段完全一致。哈希一致不代表配置或规则行为等价。本工具不执行配置脚本、规则或事务。

本地测试调用 `write_startup_profile(output, crs, installed)` 生成固定的仅加载配置，并将设置置于全部 include 之后；调用方不能提供任意文件列表。

这个独立推荐配置的双端真实加载及有限公开配置/TX 读取证据见
[`EFFECTIVE_STARTUP.zh-CN.md`](../verification/crs_offline/EFFECTIVE_STARTUP.zh-CN.md)。
该证据不把身份哈希提升为原版读取遥测，也不声称全部配置语义一致或 §2.2 完成。
