# 作者参与的 AFTER 对照证据（非独立验证）

精确版本 8973063cb5a90a8b87af1372d0f738ce8a8168be；BEFORE 为任务实际分叉
b23289e6502afcd9ecd9aa56220e2dfe5964bd8d。新建本地临时源码检出及隔离构建目录，
仅在临时副本添加公开 Rust 客户端；产品工作区未修改。所有五个配置两端均加载成功，
实际执行 60 个独立事务。bare、prefix、大小写混合选择器、literal、TX 各 12/12
有序消息数组相等，12/12 连接/请求头/请求体成功类别一致。原版重新实测的规范化
记录与 BEFORE 相等。AFTER 对照断言通过，差异为零；BEFORE 已知答案断言也通过，
其打印摘要描述旧版本差异，而非 AFTER。

bare 空值写入现已成功，后续缺失头、空值头、重复头最后为空的读取两端均得到
label=plum，并匹配 visible-plum。Rust 独有键读取为 Some("")，原版无对应公开
getter；原版键作用域可见性仅由后续规则消息推断。重复头、混合名称大小写以及
literal/TX 控制保持相等。不能据此宣称全部兼容。

复现：
```
bash t2104-evidence/reproduce.sh /workspace 8973063cb5a90a8b87af1372d0f738ce8a8168be after
python3 t2104-evidence/compare-after.py
```
客户端源码、完整输入、有序原始及规范化记录、版本和命令均保留。两端读取同一物理
配置及输入文件，执行前后校验哈希。此前 /tmp 未跨工作区重建保留，本轮从已校验
04c99f51-d04c-4a7e-a99f-fec5efad329a 恢复原字节，未重新生成；不声称跨轮 inode
连续性。当前文件仍在 /tmp/t2104-evidence；旧 86741c 失败记录保留在 prior-86741c。
原版使用 pkg-config 的未修改已安装 v3.0.17，Rust 锁定依赖 dev 客户端构建成功。
原始方法及重复头顺序见 inputs.tsv，全部调用返回见 raw.tsv。原版 URI/添加头
返回及 Rust 独有 getter 不可直接相比；连接上下文并未精确配对，规则不读取它。
不比较完整 stderr 的措辞或事务 ID，不覆盖过期、其他存储、响应阶段、审计日志。
只采集允许的非敏感版本和设置，无流量、干预调用、插桩或凭据。无产品测试、Clippy、
格式、覆盖率、安全或独立验收结论；更多限制见 README 和 AFTER.md。
