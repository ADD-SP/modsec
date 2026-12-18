# 配置本地地理数据库

Linux 构建现在需要系统 libmaxminddb 开发包（实测 1.12.2）。
生产代码不链接 libmodsecurity。配置普通本地文件：

    SecGeoLookupDb /path/to/city.mmdb
    SecRule REQUEST_HEADERS:X-Address "@geoLookup" "id:101,phase:1,pass"
    SecRule GEO:COUNTRY_CODE "@streq BR" "id:102,phase:1,deny,status:403"

路径是无引号的单个参数，相对于配置源目录（匿名文本则为当前目录）。
文件无法读取为 MaxMind 格式时，加载返回带类型原因的错误。
GeoIP .dat **尚未实现**，不会模拟或忽略。

数据库先复制到匿名临时文件，再由 libmaxminddb 映射；之后替换或截断原文件
是安全的。需要 Linux /proc/self/fd 和可写临时存储。每个编译规则集拥有自己的
快照，克隆共享不可变句柄；已有事务继续持有原规则集快照。并发查询没有全局锁。
每个数据库有独立互斥锁，将同一句柄的原生查询及记录字节复制串行化；不同数据库
互不影响。这保留 Send + Sync，而不依赖 libmaxminddb 支持并发查询。互斥锁中毒时
会恢复使用：Rust 代码展开不会留下尚未完成的原生调用或改变不可变快照。返回字段
拥有自身数据，可以比数据库存活更久。

只接受数字形式的 IPv4/IPv6；名称、无效字节均不匹配，不进行地址解析或网络通信。
这明确排除了官方的主机名解析。成功查询更新事务私有 GEO 字段；未命中不清除旧值；
新事务初始为空。可提供 COUNTRY_CODE、COUNTRY_NAME、COUNTRY_CONTINENT、CITY、
POSTAL_CODE、LATITUDE、LONGITUDE（取决于数据库实际字段），坐标保留六位小数。
整体 GEO 和普通字面量 GEO:member 目标（支持字面量和整族排除）、
规范 GEO:member 匹配变量标识、消息宏 %{GEO.member} 和 Transaction::geo_value
可读取结果；GeoDatabase::open/lookup 提供独立同步 API。

其余范围为 **HELD/开放**，不宣称兼容：旧式 GeoIP、模式/计数 GEO
目标（普通模式目标明确报错）、多次命中的遍历/动作顺序、所有宏上下文、官方进程级单例及重载行为、
特殊非空操作符尾部、完整诊断/审计一致性和其他平台。

在提供的镜像中离线运行
cargo test -p modsec --test label_semantics geo_lookup --locked 及
bash verification/geo-configured/reproduce.sh。后者仅使用本地夹具，通过公开 API
对照实测结果，含已知答案与负对照。详见证据 README 和 GEO-LOOKUP-PROFILE-001。

整体/字面量排除复现：`bash verification/geo-selectors/reproduce.sh`。
七种选择器各运行六个独立的本地夹具事务，包含缺失字段和排除负对照。
这些仅是有限范围证据，不代表完整选择器、宏、日志或配置兼容。
