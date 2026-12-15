//! Fallible local civil-time projection used by clock-backed rule variables.
//!
//! The local system-zone lookup currently uses `/etc/localtime` on Unix via
//! `tz-rs`; it deliberately does not claim to honor process `TZ`/`TZDIR`.
//! Call [`hour_in_timezone`] with a POSIX TZ string when explicit zone control
//! is required. Non-Unix local-zone lookup is explicitly unsupported.

use std::{
    error::Error,
    fmt,
    time::{SystemTime, UNIX_EPOCH},
};

/// Failure to obtain or project a local clock value.
#[derive(Debug)]
pub enum ClockError {
    /// The system clock predates Unix epoch or cannot be represented.
    SystemTime(std::time::SystemTimeError),
    /// Timezone loading or timestamp projection failed.
    TimeZone(tz::Error),
    /// Host local-zone lookup is not implemented on this platform.
    UnsupportedPlatform,
    /// The clock value cannot be represented by the timezone library.
    TimestampOutOfRange,
}

impl fmt::Display for ClockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SystemTime(error) => write!(f, "system clock error: {error}"),
            Self::TimeZone(error) => write!(f, "local timezone error: {error}"),
            Self::UnsupportedPlatform => {
                f.write_str("local timezone is unsupported on this platform")
            }
            Self::TimestampOutOfRange => f.write_str("system clock timestamp is out of range"),
        }
    }
}

impl Error for ClockError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::SystemTime(error) => Some(error),
            Self::TimeZone(error) => Some(error),
            Self::UnsupportedPlatform => None,
            Self::TimestampOutOfRange => None,
        }
    }
}

/// Return current local hour in `00..=23`, sampled at call time.
pub fn local_hour() -> Result<u8, ClockError> {
    local_component(0)
}

pub fn local_minute() -> Result<u8, ClockError> {
    local_component(1)
}
pub fn local_second() -> Result<u8, ClockError> {
    local_component(2)
}

/// Return one coherent local civil-time reading formatted as `HH:MM:SS`.
pub fn local_time() -> Result<String, ClockError> {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(ClockError::SystemTime)?
        .as_secs();
    let seconds = i64::try_from(seconds).map_err(|_| ClockError::TimestampOutOfRange)?;
    local_time_at(seconds)
}

/// Project Unix seconds through the host local zone as `HH:MM:SS`.
pub fn local_time_at(unix_seconds: i64) -> Result<String, ClockError> {
    format_time_components(local_components_at(unix_seconds)?)
}

fn format_time_components((hour, minute, second): (u8, u8, u8)) -> Result<String, ClockError> {
    Ok(format!("{hour:02}:{minute:02}:{second:02}"))
}

fn local_component(component: u8) -> Result<u8, ClockError> {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(ClockError::SystemTime)?
        .as_secs();
    let seconds = i64::try_from(seconds).map_err(|_| ClockError::TimestampOutOfRange)?;
    local_component_at(seconds, component)
}

/// Return local hour for Unix seconds, useful for deterministic callers/tests.
pub fn local_hour_at(unix_seconds: i64) -> Result<u8, ClockError> {
    local_component_at(unix_seconds, 0)
}

pub fn local_minute_at(unix_seconds: i64) -> Result<u8, ClockError> {
    local_component_at(unix_seconds, 1)
}
pub fn local_second_at(unix_seconds: i64) -> Result<u8, ClockError> {
    local_component_at(unix_seconds, 2)
}

fn local_component_at(unix_seconds: i64, component: u8) -> Result<u8, ClockError> {
    let (hour, minute, second) = local_components_at(unix_seconds)?;
    Ok(match component {
        0 => hour,
        1 => minute,
        _ => second,
    })
}

fn local_components_at(unix_seconds: i64) -> Result<(u8, u8, u8), ClockError> {
    #[cfg(unix)]
    {
        let zone = tz::TimeZone::local().map_err(ClockError::TimeZone)?;
        Ok((
            component_for_zone(&zone, unix_seconds, 0)?,
            component_for_zone(&zone, unix_seconds, 1)?,
            component_for_zone(&zone, unix_seconds, 2)?,
        ))
    }
    #[cfg(not(unix))]
    {
        let _ = unix_seconds;
        Err(ClockError::UnsupportedPlatform)
    }
}

/// Project Unix seconds through an explicit POSIX `TZ` string.
pub fn hour_in_timezone(unix_seconds: i64, timezone: &str) -> Result<u8, ClockError> {
    let zone = tz::TimeZone::from_posix_tz(timezone).map_err(ClockError::TimeZone)?;
    component_for_zone(&zone, unix_seconds, 0)
}

fn component_for_zone(
    zone: &tz::TimeZone,
    unix_seconds: i64,
    component: u8,
) -> Result<u8, ClockError> {
    let offset = zone
        .find_local_time_type(unix_seconds)
        .map_err(|error| ClockError::TimeZone(error.into()))?
        .ut_offset() as i64;
    let local_seconds = unix_seconds
        .checked_add(offset)
        .ok_or(ClockError::TimestampOutOfRange)?;
    Ok(match component {
        0 => local_seconds.div_euclid(3600).rem_euclid(24) as u8,
        1 => local_seconds.div_euclid(60).rem_euclid(60) as u8,
        _ => local_seconds.rem_euclid(60) as u8,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_zones_project_boundaries_and_reject_invalid_input() {
        assert_eq!(hour_in_timezone(0, "UTC0").unwrap(), 0);
        assert_eq!(hour_in_timezone(0, "EST5").unwrap(), 19);
        assert_eq!(hour_in_timezone(0, "JST-9").unwrap(), 9);
        assert!(hour_in_timezone(0, "").is_err());
        assert!(hour_in_timezone(i64::MAX, "JST-9").is_err());
        assert_eq!(hour_in_timezone(i64::MIN, "UTC0").unwrap(), 8);
    }

    #[test]
    fn deterministic_local_components_cover_minute_and_second_boundaries() {
        let zone = tz::TimeZone::from_posix_tz("UTC0").unwrap();
        for (stamp, expected) in [
            (0, "00:00:00"),
            (59, "00:00:59"),
            (60, "00:01:00"),
            (3_599, "00:59:59"),
            (86_399, "23:59:59"),
            (86_400, "00:00:00"),
        ] {
            let components = (
                component_for_zone(&zone, stamp, 0).unwrap(),
                component_for_zone(&zone, stamp, 1).unwrap(),
                component_for_zone(&zone, stamp, 2).unwrap(),
            );
            assert_eq!(format_time_components(components).unwrap(), expected);
        }
        for (stamp, minute, second) in [(0, 0, 0), (59, 0, 59), (60, 1, 0), (3_599, 59, 59)] {
            assert_eq!(component_for_zone(&zone, stamp, 1).unwrap(), minute);
            assert_eq!(component_for_zone(&zone, stamp, 2).unwrap(), second);
        }
    }
}
