# KEYED-REQUEST-TX-REPLAY-001

## English

Status: fixed in `T-1521` at `1a7d9fa37a186493818c544905e2aed4db751665`; permanent API regression: `cargo test -p modsec --test keyed_request_header_candidate_setvar --locked`.

This synthetic fixture uses ordinary pass/log actions and duplicate `X-Fruit` request headers. With unmodified installed ModSecurity 3.0.17, the direct rule message's `MATCHED_VAR` follows the first matching request candidate, but the downstream reader of `TX.copy` observes the first input value after per-candidate writes replay in reverse order. Pre-fix Rust returned `pear` for `apple, pear`; native returned `apple`.

Native fixture reproduction (requires `pkg-config modsecurity` reporting 3.0.17 and a C++ compiler):

```sh
g++ -std=c++17 verification/gaps/KEYED-REQUEST-TX-REPLAY-001/native.cpp -o /tmp/keyed $(pkg-config --cflags --libs modsecurity)
/tmp/keyed verification/gaps/KEYED-REQUEST-TX-REPLAY-001/rules.conf verification/gaps/KEYED-REQUEST-TX-REPLAY-001/input.tsv
```

Observed official outputs (hex decoded): `both`: direct=`apple`, downstream TX=`apple`; `rev`: direct=`pear`, downstream TX=`pear`; `single`: `apple`; `miss`: no fruit-rule message. Names are matched case-insensitively. The permanent Rust tests assert retained direct logdata remains `apple`, TX is `apple` for `apple,pear`, `pear` for `pear,apple`, and lowercase transformation contexts are used for TX copies.

The correction reverses only the candidate replay for scalar TX assignments on keyed REQUEST_HEADERS selectors; it does not change multiplicity, direct match metadata, request-name selectors, unkeyed selectors, response handling, or unrelated request collections. The checked native matrix does not cover repeated count assertions, fresh transactions, or all error paths; these are not claimed here.

## 中文

状态：已在 `T-1521` 的 `1a7d9fa37a186493818c544905e2aed4db751665` 修复；永久公开 API 回归测试：`cargo test -p modsec --test keyed_request_header_candidate_setvar --locked`。

此合成夹具使用普通 pass/log 动作及重复的 `X-Fruit` 请求头。未修改的已安装 ModSecurity 3.0.17 中，直接规则消息的 `MATCHED_VAR` 按首个匹配请求候选值确定；但每候选写入以逆序重放，因此后续读取 `TX.copy` 得到输入中的首个值。修复前 Rust 对 `apple, pear` 返回 `pear`，原版返回 `apple`。

原版夹具复现命令见英文部分。原版实测（解码十六进制）：`both` 的直接值及后续 TX 值均为 `apple`；`rev` 均为 `pear`；`single` 为 `apple`；`miss` 不产生水果规则消息。头名称大小写不敏感。永久 Rust 测试断言直接日志数据仍为 `apple`，`apple,pear` 的 TX 值为 `apple`，`pear,apple` 为 `pear`，并使用小写转换后的 TX 上下文。

修复仅调整 keyed REQUEST_HEADERS 标量 TX 赋值的候选重放顺序；不改变重复项数量、直接匹配元数据、请求头名称选择器、无键选择器、响应处理或无关请求集合。本次原版矩阵未覆盖重复计数断言、新事务及全部错误路径，因此不对此作兼容性声明。
