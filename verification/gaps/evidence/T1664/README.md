# T-1664 retained RULE-member comparison

Author-run paired measurement; not independent verification or an approval. No unsafe/FFI changes.

## Reproduction and scope

This package records native ModSecurity 3.0.17 and the Rust public API against identical physical `fixtures/*.conf` and `fixtures/input.txt` files. The native C++ client reads public transaction rule messages; the Rust client uses `Engine.load`, `Request`, and public transaction messages. It uses offline synthetic fruit labels only. Native receives the original installed reference library; no instrumentation or network traffic was used. See `raw/environment.txt`, source/license inventories, and build/runtime command logs for environment and provenance limits.

Rust comparison endpoints: parent `72bab6bd9634960fc55d3215addbc68616d8e7b7`; fixed candidate `a51e4695c90d3ac34b5e2f8aa133d689ea29faac`. The earlier participant archive also contains the initial candidate `6191990630d8e634d842908561487f475754fa32`; the current `raw/{pre,post,native}` result set is the rerun at `a51e4695`. Two independent locked/offline Rust clients were built with `RUSTFLAGS=-D warnings`; native client used `g++ -std=c++17` and `pkg-config modsecurity`. The 46 fixtures ran once in each client (138 executions), each with four ordered synthetic transactions. `raw/commands.log`, `raw/exit-status.txt`, `raw/fixtures.sha256`, and `raw/fixtures-unchanged.txt` retain exact commands/statuses/digests. `normalized.json`, `comparison.json`, and `summary.tsv` are derived summaries; raw hex output/error files are authoritative.

Reproduce in the supplied image after checkout of both Rust revisions, extracting this directory to `/tmp/t1664-study`:

```sh
git clone --shared --no-checkout <repo> /tmp/t1664-pre
git -C /tmp/t1664-pre checkout --detach 72bab6bd9634960fc55d3215addbc68616d8e7b7
git clone --shared --no-checkout <repo> /tmp/t1664-post
git -C /tmp/t1664-post checkout --detach a51e4695c90d3ac34b5e2f8aa133d689ea29faac
cd /tmp/t1664-study
./build.sh > raw/build-locked.log 2>&1
./run.sh
python3 summarize.py
```

## Findings and limits

The original `%{RULE:unknown}` retained `logdata` discrepancy is reproduced and fixed: native logs `apricot/self=`, then the ordered tail; Rust parent returns runtime `InvalidMacro` on the match, while the fixed candidate emits the empty member and tail. Distinct unknown keys, uppercase/case variants, dot and colon delimiters, omitted-member spelling, fresh/miss controls, and SecAction/SecRule variants are included. `RULE:msg`, `RULE:rev`, `REQUEST_METHOD`, and deliberate TX assignment controls are separately represented. Do not conflate assignment with retained logdata.

The bounded tests found no blanket fallback: unknown family and wrong-context member remain runtime errors in Rust, and empty or unfinished selectors remain errors; native rejects several such cases at load time while Rust reports runtime errors. This known load-vs-runtime stage difference is not fixed here. Native `RULE:` / `RULE.` load rejection is not claimed to match Rust's runtime error stage. A deliberately malformed assignment control remains discrepant. This work does not address the other issue in the original report, all macro syntax, broader transactions, audit/error logs, official suites, random testing, or complete compatibility. The report is participating evidence; independent first-stage confirmation remains required.

### 原始结果说明

本目录保存参与设计者对 ModSecurity 3.0.17 与 Rust 公共 API 的成对测量，不是独立复验或批准。双方使用相同的物理规则和输入文件；仅使用离线合成水果标签，不使用插桩、真实流量或网络。环境、来源、命令、退出状态、原始十六进制输出和文件哈希见 `raw/`。Rust 对照版本为父提交 `72bab6bd9634960fc55d3215addbc68616d8e7b7` 与修复候选 `a51e4695c90d3ac34b5e2f8aa133d689ea29faac`。

原始 `%{RULE:unknown}` 保留日志数据差异已复现并修复：原生端输出 `apricot/self=` 后接有序 tail；Rust 父版本在匹配时返回运行期 `InvalidMacro`，修复版本输出空成员及 tail。覆盖不同未知键、大小写、点号/冒号、缺省成员、未命中事务、SecRule/SecAction，以及单独的已知成员、请求方法和 TX 赋值对照。未知家族、错误上下文、空成员和未闭合宏仍保留 Rust 错误；若原生在加载期拒绝而 Rust 在运行期报错，此阶段差异尚未解决。错误赋值控制仍不一致，不能把赋值与保留日志数据混为一谈。此参与者证据仍需独立第一阶段确认，且不声称覆盖其他差异或完整兼容性。
