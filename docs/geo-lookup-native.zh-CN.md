# 本地 GEO 查询的原生依赖

`SecGeoLookupDb` 通过 libmaxminddb 读取本地 MaxMind DB，并通过系统
`libGeoIP` 读取旧版 GeoIP City Rev1（`GeoIPCity.dat`）。旧版读取器仅接受
City 数据库版本；仅含国家信息的 GeoIP 文件及无法识别的格式会被拒绝。
查询只接受数字 IP 地址，不解析主机名，也不访问网络。

构建 `modsec` 需要 libmaxminddb 和 GeoIP 的开发头文件及可链接库
（`maxminddb` 和 `GeoIP`）。旧版实现使用 GeoIP 的 `GeoIP_open`、
`GeoIP_record_by_addr`、`GeoIPRecord_delete` 和 `GeoIP_delete` API。
GeoIP 使用 LGPL-2.1-or-later 许可证；libmaxminddb 使用 Apache-2.0。
这些是系统原生依赖，不是 Cargo 依赖，因此 Cargo.lock 不会固定或安装它们。
打包时须提供兼容库，并遵守各自的许可证声明及重新链接条款。

原生适配层会在加载时将配置文件快照复制到匿名临时文件。GeoIP 的内存缓存
模式会将旧版数据库载入所拥有的句柄；每条记录在释放前复制到有界结果存储。
每个数据库使用独立 Rust 互斥锁串行化查询与复制。当前快照适配层使用 POSIX
临时文件 API 和 `/proc/self/fd`，因此原生 GEO 后端目前仅支持 Linux。尚未声称
支持其他平台；移植时须提供等价的不可变快照语义，并重新运行 GEO 生命周期与
并发测试。

旧版 GEO 回归测试使用 Appendix A 安装的夹具：
`/opt/modsecurity-3.0.17/test/test-cases/data/geo/GeoIPCity.dat`。本仓库不
包含或再分发该数据库。测试使用前会校验其 SHA-256，因此需要 Appendix A
源码安装；在任意开发环境中并非自包含测试。
