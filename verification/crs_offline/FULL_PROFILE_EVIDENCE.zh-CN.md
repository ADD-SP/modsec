# 全配置文件来源绑定回执

`full_profile_evidence.py` 使用隔离 Python 验证挂载参考包的 `SHA256SUMS`，核对其中声明的 CRS 版本、附录 A 提交和归档摘要，测量本地 CRS 导出树全部普通文件，并与成功的 `startup_receipt.py` 结果关联。它会重新计算每个来源快照的哈希，并要求精确的 setup 文件及有序 27 条规则文件路径。遇到未完成回执或任何不匹配时失败关闭：

```sh
python3 verification/crs_offline/full_profile_evidence.py \
  /path/to/startup-receipt.json /path/to/full-profile-evidence.json
```

当关联回执包含 Rust 有序读取记录时，此项验证可证明本地来源身份及已观测到的 Rust 文件读取。未经修改的 `/usr/local` ModSecurity v3.0.17 公共 API 不提供逐文件 include 遥测；成功加载和有限公共读取值不会被误报为原生逐文件读取。夹具导出缺少 `.git` 和固定归档字节，因此记录权威固定提交来源，但无法以密码学方式证明本地树与该提交完全一致。测量树哈希仅代表本次运行的身份。启动回执不代表完整语义兼容或阶段就绪。
