//! Safe access to the process CPU clock used by ModSecurity's DURATION.
//!
//! Values are seconds as `f64` from `CLOCK_PROCESS_CPUTIME_ID`. Unlike the
//! native `cpu_seconds()` helper, this component does not fall back to
//! `clock()` if the clock read fails; it returns the operating-system error.
//! This is not wall time.

/// Read process CPU time in seconds from the operating system's process clock.
///
/// The source has nanosecond resolution where supported; the returned floating
/// point value is approximate. Unlike elapsed wall time, sleeping does not
/// necessarily advance this clock.
pub fn process_cpu_seconds() -> Result<f64, nix::errno::Errno> {
    let time = nix::time::clock_gettime(nix::time::ClockId::CLOCK_PROCESS_CPUTIME_ID)?;
    Ok(time.tv_sec() as f64 + time.tv_nsec() as f64 / 1_000_000_000.0)
}

#[cfg(test)]
mod tests {
    #[test]
    fn process_clock_is_finite_and_non_decreasing() {
        let first = super::process_cpu_seconds().unwrap();
        let second = super::process_cpu_seconds().unwrap();
        assert!(first.is_finite());
        assert!(second.is_finite());
        assert!(second >= first);
    }
}
