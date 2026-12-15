# Scoped `expirevar` support

`expirevar:ip.NAME=SECONDS` sets an expiry for one member of the already-bound IP collection. `SECONDS` must be an unsigned integer representable as `u64`; malformed or overflowing values return a typed transaction error. Expiry is applied to the existing collection store key and does not create a missing member. Subsequent writes preserve the deadline; a later expiry action replaces it. Zero seconds expires immediately. Other collection targets, including legacy `GLOBAL`, are deliberately unsupported and error rather than being silently ignored. This is a verified subset, not complete native compatibility.

## 原生 IP 成员过期支持范围

`expirevar:ip.NAME=SECONDS` 为已绑定 IP 集合中的单个成员设置过期时间。`SECONDS` 必须是可由 `u64` 表示的无符号整数；格式错误或溢出会返回有类型的事务错误。过期作用于现有集合存储键，不会创建缺失成员。后续写入保留期限，后续过期动作会替换期限。零秒立即过期。其他集合目标（包括旧版 `GLOBAL`）明确不支持，并返回错误，不会静默忽略。这是经过验证的子集，不代表完整原生兼容。

## Native evidence

The controlled local v3.0.17 measurement and exact inputs/results are recorded in [`verification/evidence/T-902-native-expirevar.md`](../verification/evidence/T-902-native-expirevar.md). It used synthetic fruit labels, one writer and independent read-only transactions on shared in-memory state. At 0.900153–0.900213 s the 2-second member was present; at 2.201937–2.202017 s it was absent, while a same-key no-expiry control persisted and an alternate key was isolated. The exact boundary was not sampled. Scope limitations and reproduction steps are in that report.
