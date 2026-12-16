# T-1532 keyed response replay evidence

## Measured behavior and regression oracle

The physical inputs and original-client outcomes are retained in `verification/t1532-keyed-response/native/`; source artifact `3d2820a9-f43b-480d-92f1-c31c4a9acf83` (SHA-256 `514da97b7449ad4c06aeb255740e2bb6403a378690c356962cbe87900cb686a9`) contains the unmodified local ModSecurity v3.0.17 C++17 client, configurations, and output. Reproduce its native outcomes with `cd verification/t1532-keyed-response/native && sh reproduce.sh`.

The regression uses the *same* forward physical sequence (`X-Basket=plum; x-bASKET=plum; X-Peach=pear; x-pEACH=pear`) with each selector order, then the same reversed physical sequence (`x-pEACH=pear; X-Peach=pear; x-bASKET=plum; X-Basket=plum`) with each selector order. Selector order and physical-input orientation are independent dimensions. For each paired selector case, hits are 4; the trace and final copied TX label/value match the checked-in native fixture:

| Selectors | Physical sequence | Trace suffix after `seed/` | Final TX label/value |
|---|---|---|---|
| Basket\|Peach | forward | `x-bASKET/X-Basket/x-pEACH/X-Peach` | `X-Peach/pear` |
| Basket\|Peach | reversed | `X-Basket/x-bASKET/X-Peach/x-pEACH` | `x-pEACH/pear` |
| Peach\|Basket | forward | `x-pEACH/X-Peach/x-bASKET/X-Basket` | `X-Basket/plum` |
| Peach\|Basket | reversed | `X-Peach/x-pEACH/X-Basket/x-bASKET` | `x-bASKET/plum` |

Direct rule-event `MATCHED_VAR_NAME`/value and phase-5 TX readback are asserted against the corresponding native output, independently of the full trace and count reader. See `verification/gaps/RESPONSE-KEYED-CANDIDATE-TX-002.md` for the original public counterexample, scope, and paired post-fix measurement. The current regression command is `cargo test --locked -p modsec --test keyed_response_replay` (1 test passed at checkout `6417b9a5423a15143cd369d859daedc7ad5c6db6`). No claim is made about interleaved unrelated groups or a general candidate-order rule.

## 中文记录

原始物理输入及官方实现结果保存在 `verification/t1532-keyed-response/native/`。来源 artifact `3d2820a9-f43b-480d-92f1-c31c4a9acf83`（SHA-256 `514da97b7449ad4c06aeb255740e2bb6403a378690c356962cbe87900cb686a9`）包含未经修改的本机 ModSecurity v3.0.17 C++17 客户端、配置和输出。可在该目录执行 `sh reproduce.sh` 重现原版结果。

回归使用完全相同的正向物理顺序，并分别测试 Basket|Peach 与 Peach|Basket selector；再对完全相同的反向物理顺序分别测试两种 selector。selector 顺序与物理输入方向是独立维度。表中各轨迹后缀、计数及最终 TX 标签/值均与原版夹具结果一致。测试分别断言直接规则事件的 `MATCHED_VAR_NAME`/值、完整轨迹、计数及 phase-5 TX 回读。原始公开反例、范围和修复后对照见 `verification/gaps/RESPONSE-KEYED-CANDIDATE-TX-002.md`。命令 `cargo test --locked -p modsec --test keyed_response_replay` 在检出 `6417b9a5423a15143cd369d859daedc7ad5c6db6` 上通过（1 项测试）。不对无关交错组或一般候选顺序作结论。
