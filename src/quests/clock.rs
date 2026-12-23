//! Today's day number from the player's clock, in the local time zone on the web and in the
//! Android app, so quests change at the player's own midnight. The desktop build is UTC,
//! which is close enough for a daily roll and needs no time zone database.

/// Milliseconds in a day.
const DAY_MS: f64 = 86_400_000.0;

/// Days since 1 January 1970.
#[cfg(target_arch = "wasm32")]
pub fn today() -> i64 {
    let now = js_sys::Date::new_0();
    // `getTimezoneOffset` is minutes *behind* UTC (Jakarta gives -420).
    day_in_zone(now.get_time(), -now.get_timezone_offset() * 60_000.0)
}

/// Days since 1 January 1970.
#[cfg(not(target_arch = "wasm32"))]
pub fn today() -> i64 {
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as f64)
        .unwrap_or(0.0);
    day_in_zone(ms, local_offset_ms(ms))
}

/// How far the phone's time zone is ahead of UTC.
#[cfg(target_os = "android")]
fn local_offset_ms(utc_ms: f64) -> f64 {
    crate::phone::zone::offset_ms(utc_ms)
}

/// The desktop build keeps to UTC.
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
fn local_offset_ms(_utc_ms: f64) -> f64 {
    0.0
}

/// The day it is at `utc_ms` in a zone `offset_ms` ahead of UTC (Jakarta: 7 hours).
pub fn day_in_zone(utc_ms: f64, offset_ms: f64) -> i64 {
    day_of(utc_ms + offset_ms)
}

/// The day a timestamp in ms falls on.
pub fn day_of(ms: f64) -> i64 {
    (ms / DAY_MS).floor() as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_start_at_midnight() {
        assert_eq!(day_of(0.0), 0);
        assert_eq!(day_of(DAY_MS - 1.0), 0);
        assert_eq!(day_of(DAY_MS), 1);
        assert_eq!(day_of(-1.0), -1);
    }

    #[test]
    fn a_day_changes_at_the_local_midnight() {
        const HOUR: f64 = 3_600_000.0;
        // 17:00 UTC is midnight in Jakarta.
        let midnight = 20_810.0 * DAY_MS - 7.0 * HOUR;
        assert_eq!(day_in_zone(midnight - 1.0, 7.0 * HOUR), 20_809);
        assert_eq!(day_in_zone(midnight, 7.0 * HOUR), 20_810);
        // Five hours behind UTC the day is still the one before at 03:00 UTC.
        assert_eq!(
            day_in_zone(20_810.0 * DAY_MS + 3.0 * HOUR, -5.0 * HOUR),
            20_809
        );
        assert_eq!(day_in_zone(midnight, 0.0), day_of(midnight));
    }

    #[test]
    fn the_clock_reads_a_day_after_2026() {
        // 1 Jan 2026 is day 20454.
        assert!(today() >= 20_454);
    }
}
