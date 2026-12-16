# T-1532 keyed response replay evidence

The native client and physical inputs/configurations are preserved under `verification/t1532-keyed-response/native/` from designer evidence artifact `3d2820a9-f43b-480d-92f1-c31c4a9acf83` (SHA-256 `514da97b7449ad4c06aeb255740e2bb6403a378690c356962cbe87900cb686a9`). That evidence identifies unmodified local ModSecurity v3.0.17, C++17 and `sh reproduce.sh`; it records paired selectors, duplicate name spellings, reverse selector/input, unique, fresh, miss and lowercase controls. Native pair-none expected trace is seed/Basket-lower/Basket-upper/Peach-lower/Peach-upper, count 4, final label Peach/pear; reversed selectors yield Peach group then Basket group and Basket/plum.

## Current Rust reproduction (author, checkpoint 5da04c2b)

`cargo test -p modsec --test keyed_response_replay --locked` currently FAILS on exact trace assertion with the identical `cases.tsv` paired headers and `pair-none.conf` selector semantics. Rust observed `seed/RESPONSE_HEADERS:X-Basket/RESPONSE_HEADERS:x-bASKET/RESPONSE_HEADERS:X-Peach/RESPONSE_HEADERS:x-pEACH`, whereas native evidence records `seed/RESPONSE_HEADERS:x-bASKET/RESPONSE_HEADERS:X-Basket/RESPONSE_HEADERS:x-pEACH/RESPONSE_HEADERS:X-Peach`. Thus tests discriminate an unresolved order mismatch even after name/value association correction. No broad order claim is made.

中文：`verification/t1532-keyed-response/native/` 保留参与设计者提供的原版 C++ 客户端、物理输入、八份配置及输出；来源 artifact SHA-256 为 `514da97b7449ad4c06aeb255740e2bb6403a378690c356962cbe87900cb686a9`。原版 v3.0.17、C++17 命令为 `sh reproduce.sh`。双 selector 原版计数为4，轨迹按 Basket 小写/大写、Peach 小写/大写，最终 Peach/pear；反转 selector 后最终 Basket/plum。作者在 checkpoint `5da04c2b` 的 Rust 同文件语义复现仍失败：Rust 轨迹为 Basket 大写/小写、Peach 大写/小写，与原版实际结果不同。未宣称一般性顺序规律。
