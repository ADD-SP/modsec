# Process CPU clock

`modsec::process_clock::process_cpu_seconds()` safely reads the operating system's process CPU clock and returns seconds as an approximate `f64`. It is process-wide CPU time, not elapsed wall time: sleeping may not advance it, and unrelated work in the same process can. The OS clock read can fail, so callers must handle the returned `nix::errno::Errno`. The component does not implement transaction `DURATION` or promise equivalence with ModSecurity's measurement until that behavior is independently established.

## 中文

`modsec::process_clock::process_cpu_seconds()` 通过安全 Rust 读取操作系统的进程 CPU 时钟，并以近似 `f64` 秒数返回。该值是整个进程的 CPU 时间，而非墙钟经过时间：休眠可能不会使其增加，同一进程中的其他工作则可能使其增加。操作系统时钟读取可能失败，调用方必须处理返回的 `nix::errno::Errno`。此组件尚未实现事务 `DURATION`；在独立确认行为之前，也不承诺与 ModSecurity 的计时方式等价。
