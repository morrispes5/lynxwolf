//! Today's day number from the player's clock. On the web it follows the local time zone,
//! so quests change at the player's own midnight; natively (desktop, the Android app) it
//! is UTC, which is close enough for a daily roll and needs no time zone database.

/// Milliseconds in a day.
const DAY_MS: f64 = 86_400_000.0;

/// Days since 1 January 1970.
#[cfg(target_arch = "wasm32")]
pub fn today() -> i64 {
    let now = js_sys::Date::new_0();
    // `getTimezoneOffset` is minutes *behind* UTC (Jakarta gives -420).
    let local_ms = now.get_time() - now.get_timezone_offset() * 60_000.0;
    day_of(local_ms)
}

/// Days since 1 January 1970, UTC.
#[cfg(not(target_arch = "wasm32"))]
pub fn today() -> i64 {
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as f64)
        .unwrap_or(0.0);
    day_of(ms)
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
    fn the_clock_reads_a_day_after_2026() {
        // 1 Jan 2026 is day 20454.
        assert!(today() >= 20_454);
    }
}
