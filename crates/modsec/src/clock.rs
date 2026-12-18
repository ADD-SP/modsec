//! Fallible local civil-time projection used by clock-backed rule variables.
//!
//! On Unix, named process `TZ` values are resolved only beneath the system
//! zoneinfo directory; `TZDIR` and arbitrary paths are deliberately ignored.
//! Without `TZ`, the system local zone is used. Non-Unix lookup is unsupported.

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
    /// A requested process timezone is invalid or unavailable.
    InvalidTimeZone(String),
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
            Self::InvalidTimeZone(name) => write!(f, "invalid or unavailable timezone: {name}"),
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
            Self::InvalidTimeZone(_) => None,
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

/// Return local calendar components as (year, month, day, ISO weekday).
pub fn local_date() -> Result<(i32, u8, u8, u8), ClockError> {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(ClockError::SystemTime)?
        .as_secs();
    let seconds = i64::try_from(seconds).map_err(|_| ClockError::TimestampOutOfRange)?;
    local_date_at(seconds)
}

/// Project Unix seconds into (year, month, day, ISO weekday) in the local zone.
pub fn local_date_at(unix_seconds: i64) -> Result<(i32, u8, u8, u8), ClockError> {
    #[cfg(unix)]
    {
        let zone = process_timezone()?;
        let offset = zone
            .find_local_time_type(unix_seconds)
            .map_err(|error| ClockError::TimeZone(error.into()))?
            .ut_offset() as i64;
        let local = unix_seconds
            .checked_add(offset)
            .ok_or(ClockError::TimestampOutOfRange)?;
        civil_date(local.div_euclid(86_400))
    }
    #[cfg(not(unix))]
    {
        let _ = unix_seconds;
        Err(ClockError::UnsupportedPlatform)
    }
}

fn civil_date(days: i64) -> Result<(i32, u8, u8, u8), ClockError> {
    let z = days
        .checked_add(719_468)
        .ok_or(ClockError::TimestampOutOfRange)?;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    year += i64::from(month <= 2);
    let weekday = (days + 3).rem_euclid(7) + 1;
    let year = i32::try_from(year).map_err(|_| ClockError::TimestampOutOfRange)?;
    Ok((year, month as u8, day as u8, weekday as u8))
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
        let zone = process_timezone()?;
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

#[cfg(unix)]
fn process_timezone() -> Result<tz::TimeZone, ClockError> {
    use std::{env, fs};
    let Some(name) = env::var_os("TZ") else {
        return tz::TimeZone::local().map_err(ClockError::TimeZone);
    };
    let name = name
        .to_str()
        .ok_or_else(|| ClockError::InvalidTimeZone("non-UTF-8 TZ".into()))?;
    if name.is_empty() {
        return Err(ClockError::InvalidTimeZone(name.into()));
    }
    let identifier = name.strip_prefix(':').unwrap_or(name);
    let force_zoneinfo = name.starts_with(':');
    if identifier.starts_with('/') {
        return Err(ClockError::InvalidTimeZone(name.into()));
    }
    let named_zone = force_zoneinfo
        || identifier.contains('/')
            && !identifier.split('/').any(|part| {
                part.is_empty()
                    || part == "."
                    || part == ".."
                    || !part
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-' || b == b'+')
            });
    if identifier.contains('/') && !named_zone {
        return Err(ClockError::InvalidTimeZone(name.into()));
    }
    if !named_zone {
        return tz::TimeZone::from_posix_tz(name)
            .map_err(|_| ClockError::InvalidTimeZone(name.into()));
    }
    let path = std::path::Path::new("/usr/share/zoneinfo").join(identifier);
    let bytes = fs::read(path).map_err(|_| ClockError::InvalidTimeZone(name.into()))?;
    tz::TimeZone::from_tz_data(&bytes).map_err(|_| ClockError::InvalidTimeZone(name.into()))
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
fn civil_date_at_zone(
    zone: &tz::TimeZone,
    unix_seconds: i64,
) -> Result<(i32, u8, u8, u8), ClockError> {
    let offset = zone
        .find_local_time_type(unix_seconds)
        .map_err(|error| ClockError::TimeZone(error.into()))?
        .ut_offset() as i64;
    let local = unix_seconds
        .checked_add(offset)
        .ok_or(ClockError::TimestampOutOfRange)?;
    civil_date(local.div_euclid(86_400))
}

// One zone lookup and one instant for automatic audit record/index correlation.
pub(crate) fn audit_stamp_at(instant: SystemTime) -> Result<(String, i16), ClockError> {
    let seconds = instant
        .duration_since(UNIX_EPOCH)
        .map_err(ClockError::SystemTime)?
        .as_secs();
    let seconds = i64::try_from(seconds).map_err(|_| ClockError::TimestampOutOfRange)?;
    #[cfg(unix)]
    {
        let zone = process_timezone()?;
        let offset = zone
            .find_local_time_type(seconds)
            .map_err(|error| ClockError::TimeZone(error.into()))?
            .ut_offset();
        let local = seconds
            .checked_add(i64::from(offset))
            .ok_or(ClockError::TimestampOutOfRange)?;
        let (year, month, day, _) = civil_date(local.div_euclid(86400))?;
        let hour = local.rem_euclid(86400) / 3600;
        let minute = local.rem_euclid(3600) / 60;
        let second = local.rem_euclid(60);
        let month = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ][usize::from(month - 1)];
        let offset = i16::try_from(offset / 60).map_err(|_| ClockError::TimestampOutOfRange)?;
        Ok((
            format!("{day:02}/{month}/{year:04}:{hour:02}:{minute:02}:{second:02}"),
            offset,
        ))
    }
    #[cfg(not(unix))]
    {
        let _ = seconds;
        Err(ClockError::UnsupportedPlatform)
    }
}

// Native JSON uses strftime("%c") in the ordinary C locale. Keep the existing
// bounded timezone policy; arbitrary process locales are not supported.
pub(crate) fn audit_json_stamp_at(instant: SystemTime) -> Result<String, ClockError> {
    let (stamp, offset) = audit_stamp_at(instant)?;
    let seconds = instant
        .duration_since(UNIX_EPOCH)
        .map_err(ClockError::SystemTime)?
        .as_secs();
    let seconds = i64::try_from(seconds).map_err(|_| ClockError::TimestampOutOfRange)?;
    let local = seconds
        .checked_add(i64::from(offset) * 60)
        .ok_or(ClockError::TimestampOutOfRange)?;
    let (_, _, day, weekday) = civil_date(local.div_euclid(86400))?;
    let weekday = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][usize::from(weekday - 1)];
    Ok(format!(
        "{weekday} {} {day:2} {} {}",
        &stamp[3..6],
        &stamp[12..20],
        &stamp[7..11]
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn child_process_timezone_projection() {
        const CHILD: &str = "MODSEC_CLOCK_TZ_CHILD";
        if let Ok(zone) = std::env::var(CHILD) {
            if zone == "<omitted>" {
                assert!(std::env::var_os("TZ").is_none());
                let stamp = 1_704_067_200;
                let native = tz::TimeZone::local().unwrap();
                let offset = native.find_local_time_type(stamp).unwrap().ut_offset() as i64;
                assert_eq!(
                    local_date_at(stamp).unwrap(),
                    civil_date((stamp + offset).div_euclid(86_400)).unwrap()
                );
                return;
            }
            let expected = match zone.as_str() {
                ":UTC" => (2024, 1, 1, 1),
                "America/Los_Angeles" => (2023, 12, 31, 7),
                _ => panic!("unexpected test zone"),
            };
            for (stamp, expected_date, expected_time) in [
                (
                    1_704_067_199,
                    (2023, 12, 31, 7),
                    if zone == ":UTC" {
                        "23:59:59"
                    } else {
                        "15:59:59"
                    },
                ),
                (
                    1_704_067_200,
                    expected,
                    if zone == ":UTC" {
                        "00:00:00"
                    } else {
                        "16:00:00"
                    },
                ),
                (
                    1_704_153_600,
                    if zone == ":UTC" {
                        (2024, 1, 2, 2)
                    } else {
                        (2024, 1, 1, 1)
                    },
                    if zone == ":UTC" {
                        "00:00:00"
                    } else {
                        "16:00:00"
                    },
                ),
            ] {
                assert_eq!(local_date_at(stamp).unwrap(), expected_date);
                assert_eq!(local_time_at(stamp).unwrap(), expected_time);
            }
            assert_eq!(
                audit_json_stamp_at(UNIX_EPOCH + std::time::Duration::from_secs(1_704_067_200))
                    .unwrap(),
                if zone == ":UTC" {
                    "Mon Jan  1 00:00:00 2024"
                } else {
                    "Sun Dec 31 16:00:00 2023"
                }
            );
            assert_eq!(
                local_time_at(1_704_067_200).unwrap(),
                if zone == ":UTC" {
                    "00:00:00"
                } else {
                    "16:00:00"
                }
            );
            return;
        }
        for zone in [":UTC", "America/Los_Angeles", "<omitted>"] {
            let mut command = std::process::Command::new(std::env::current_exe().unwrap());
            command
                .args(["--exact", "clock::tests::child_process_timezone_projection"])
                .env(CHILD, zone);
            if zone != "<omitted>" {
                command.env("TZ", zone);
            } else {
                command.env_remove("TZ");
            }
            let status = command.status().unwrap();
            assert!(status.success(), "child failed for TZ={zone}");
        }
    }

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
    fn civil_dates_cover_epoch_leap_day_rollover_and_iso_weekdays() {
        assert_eq!(civil_date(0).unwrap(), (1970, 1, 1, 4));
        assert_eq!(civil_date(19_782).unwrap(), (2024, 2, 29, 4));
        assert_eq!(civil_date(19_783).unwrap(), (2024, 3, 1, 5));
        assert_eq!(civil_date(19_784).unwrap(), (2024, 3, 2, 6));
    }

    #[test]
    fn civil_date_rejects_years_outside_public_representation() {
        let min_days = days_from_civil(i64::from(i32::MIN), 1, 1);
        let max_days = days_from_civil(i64::from(i32::MAX), 12, 31);
        assert!(civil_date(min_days).is_ok());
        assert!(civil_date(max_days).is_ok());
        assert!(matches!(
            civil_date(min_days - 1),
            Err(ClockError::TimestampOutOfRange)
        ));
        assert!(matches!(
            civil_date(max_days + 1),
            Err(ClockError::TimestampOutOfRange)
        ));
    }

    fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
        let adjusted = year - i64::from(month <= 2);
        let era = adjusted.div_euclid(400);
        let yoe = adjusted - era * 400;
        let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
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

    #[test]
    fn fixed_instants_assert_every_civil_component_across_year_rollover() {
        // 2024-01-01 00:00:00 UTC: Los Angeles is still on the previous year.
        for (zone_name, stamp, date, time) in [
            ("UTC0", 1_704_067_200, (2024, 1, 1, 1), (0, 0, 0)),
            ("PST8", 1_704_067_200, (2023, 12, 31, 7), (16, 0, 0)),
            ("UTC0", 1_704_153_600, (2024, 1, 2, 2), (0, 0, 0)),
            ("PST8", 1_704_153_600, (2024, 1, 1, 1), (16, 0, 0)),
        ] {
            let zone = tz::TimeZone::from_posix_tz(zone_name).unwrap();
            assert_eq!(civil_date_at_zone(&zone, stamp).unwrap(), date);
            assert_eq!(
                (
                    component_for_zone(&zone, stamp, 0).unwrap(),
                    component_for_zone(&zone, stamp, 1).unwrap(),
                    component_for_zone(&zone, stamp, 2).unwrap(),
                ),
                time,
                "{zone_name} at {stamp}"
            );
        }
    }
}
