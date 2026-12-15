# Process CPU clock

`modsec::process_clock::process_cpu_seconds()` safely reads the operating system's process CPU clock and returns seconds as an approximate `f64`. `Transaction::elapsed_cpu_seconds()` subtracts the sample taken when that transaction was created; it is process-wide CPU time, not wall time, so sleeping may not advance it and unrelated work in the same process can. Construction and observation can both fail to sample the clock, and the transaction method reports such failures as `TransactionError::ProcessClock` rather than substituting a value. Its floating-point result preserves fractional seconds; this does not claim parity with native ModSecurity `DURATION`, whose rule-visible string conversion/truncation and precise sampling behavior have not been established here. This is a clock component, not DURATION rule-variable wiring.

## 中文

`modsec::process_clock::process_cpu_seconds()` 通过安全 Rust 读取操作系统的进程 CPU 时钟，并以近似 `f64` 秒数返回。`Transaction::elapsed_cpu_seconds()` 减去事务创建时采样值；这是整个进程的 CPU 时间而非墙钟时间，因此休眠可能不会使其增加，同一进程中的其他工作则可能使其增加。创建和读取时采样都可能失败，事务方法以 `TransactionError::ProcessClock` 返回错误，不会替换为伪造值。浮点结果保留小数秒；这不表示与 ModSecurity 原生 `DURATION` 等价，其规则可见字符串转换/截断及精确采样行为尚未在此确认。此处是时钟组件，并非 DURATION 规则变量接线。
