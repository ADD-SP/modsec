# 地理位置查询：有限支持

引擎接受无参数的 `@geoLookup`（ASCII 大小写不敏感，允许尾随空格）。
未配置地理位置数据库时，已存在的候选值不匹配；`!@geoLookup` 匹配。
候选值不存在时，两种写法都不匹配。输入按字节处理，不解析地址或域名。

`SecGeoLookupDb` 明确报不支持，不会静默忽略。数据库查询、GEO 字段以及
带非空尾部的操作符仍未实现。提供的原生 v3.0.17 构建同时支持 GeoIP 和
MaxMind，能够加载本地测试数据库；不能把这个 Rust 子集说成不含可选组件的
原生构建，也不能宣称完整兼容地理位置查询。

执行 `cargo test -p modsec --locked --test label_semantics geo_lookup` 运行永久
回归；执行 `bash verification/geo-profile/reproduce.sh` 复现离线原生测量。
精确范围、原始证据及 HELD 待验工作见
`verification/gaps/GEO-LOOKUP-PROFILE-001.md`。不使用真实地址、网络或虚构数据库结论。

MaxMind 配置支持已替代最初的“仅未配置”限制，参见[配置指南](geo-configured.zh-CN.md)。旧式 GeoIP 等范围仍待完成。

未配置数据库时，查找也接受单独的请求头及 TX 计数目标，包括零计数，
并使用正常的转换和取反流程。不声称计数联合目标、已配置数据库的计数
或其他计数族兼容。复现：`bash verification/geo-profile/count-reproduce.sh`；
范围与证据：`verification/geo-profile/COUNT.md`。
