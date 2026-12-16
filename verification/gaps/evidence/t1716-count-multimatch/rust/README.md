# Corrected Rust paired replay / 修正后 Rust 配对回放

## English

`consumer` is the committed example `crates/modsec/examples/t1716_count_rounds.rs`. `run.sh` loads the physical `../native/rules.conf`, `inputs.tsv` and `keys.txt` directly, exactly as retained for the native run. It does not execute a native binary or edit either physical input. The separately retained Rust stdout/stderr are the actual public Engine API observations. `check.py` validates all rows against the shared case table and its bounded observed rules (including original/intermediate/final transforms, off controls, repeated/unchanged rounds and phase availability), plus ordered labels and downstream TX readbacks.

Allowlisted reproduction environment: Linux `6.8.0-155-generic x86_64`; `rustc 1.100.1 (20ddd0171 2026-11-25)`; Cargo `1.100.1 (3acc79c0c 2026-11-05)`; `pkg-config modsecurity` reports `3.0.17`. Native source/archive and build configuration are documented in `../native/README.md` and `environment.txt`; native observations are reused, not rerun. No full process environment, credentials, network inputs, or binaries are retained. `Cargo.lock` was unchanged.

From the repository root:

```sh
verification/gaps/evidence/t1716-count-multimatch/rust/run.sh
```

The script runs these operations in sequence, with each result separately captured:

```sh
CARGO_TARGET_DIR=/tmp/modsec-t1716-corrected-rust-target RUSTFLAGS='-D warnings' cargo build --locked -p modsec --example t1716_count_rounds
CARGO_TARGET_DIR=/tmp/modsec-t1716-corrected-rust-target RUSTFLAGS='-D warnings' cargo run --locked -p modsec --example t1716_count_rounds -- verification/gaps/evidence/t1716-count-multimatch/native/rules.conf verification/gaps/evidence/t1716-count-multimatch/native/inputs.tsv verification/gaps/evidence/t1716-count-multimatch/native/keys.txt
python3 verification/gaps/evidence/t1716-count-multimatch/rust/check.py
```

Recorded on the corrected Rust source: build exit 0, replay exit 0, checker exit 0. The result covers the source revision and configuration used for this run; see the surrounding task report for checkpoint SHA and full engineering gates.

## 中文

`consumer` 即已提交的示例 `crates/modsec/examples/t1716_count_rounds.rs`。`run.sh` 直接加载与原生运行相同的物理 `../native/rules.conf`、`inputs.tsv` 和 `keys.txt`，不执行原生二进制，也不修改物理输入。Rust stdout/stderr 保存真实公开 Engine API 观察。`check.py` 根据共享用例表及限定的观测规则检查全部行（包括原值/中间值/最终值、关闭控制、重复/不变轮次、阶段可用性），并校验有序标签和下游 TX 回读。

允许记录的环境：Linux `6.8.0-155-generic x86_64`；`rustc 1.100.1 (20ddd0171 2026-11-25)`；Cargo `1.100.1 (3acc79c0c 2026-11-05)`；`pkg-config modsecurity` 为 `3.0.17`。原生源码/归档及构建配置见 `../native/README.md` 与 `environment.txt`；复用原生观察，未重跑。未保留完整进程环境、凭据、网络输入或二进制。`Cargo.lock` 未修改。

在仓库根目录运行：

```sh
verification/gaps/evidence/t1716-count-multimatch/rust/run.sh
```

脚本依次运行上方相同的锁定构建、Rust 实际回放及检查命令，并分别保存结果。修正后源码实测：构建退出码 0、回放退出码 0、检查器退出码 0。结论仅适用于本次运行源码版本及配置；检查点 SHA 与完整工程检查见任务报告。
