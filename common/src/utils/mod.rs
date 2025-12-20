use chrono::Utc;

static FIVE_SECONDS_IN_MILLISECOND: i64 = 1000 * 5;

pub fn normalize_ts(ts: i64) -> i64 {
    ts + (20 - (ts % 20)) % 20
}

pub fn get_scheduled_time(ts: i64) -> i64 {
    let now = Utc::now().timestamp_millis();
    get_scheduled_time_at(ts, now)
}

fn get_scheduled_time_at(ts: i64, now: i64) -> i64 {
    let minimum = now + FIVE_SECONDS_IN_MILLISECOND;
    if ts < minimum {
        normalize_ts(minimum)
    } else {
        normalize_ts(ts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---------------- normalize_ts ----------------

    #[test]
    fn normalize_ts_keeps_exact_multiples() {
        assert_eq!(normalize_ts(0), 0);
        assert_eq!(normalize_ts(20), 20);
        assert_eq!(normalize_ts(1000), 1000);
    }

    #[test]
    fn normalize_ts_rounds_up_correctly() {
        assert_eq!(normalize_ts(1), 20);
        assert_eq!(normalize_ts(19), 20);
        assert_eq!(normalize_ts(21), 40);
        assert_eq!(normalize_ts(39), 40);
    }

    #[test]
    fn normalize_ts_is_always_multiple_of_20() {
        for ts in 0..1000 {
            let normalized = normalize_ts(ts);
            assert_eq!(
                normalized % 20,
                0,
                "normalized={} ts={}",
                normalized,
                ts
            );
        }
    }

    #[test]
    fn normalize_ts_is_monotonic_and_bounded() {
        for ts in 0..1000 {
            let normalized = normalize_ts(ts);
            assert!(normalized >= ts, "ts={}", ts);
            assert!(normalized < ts + 20, "ts={}", ts);
        }
    }

    // ---------------- get_scheduled_time_at ----------------

    #[test]
    fn past_timestamp_is_clamped_to_now_plus_five_seconds() {
        let now = 1_000_000;
        let ts = now - 10_000;

        let scheduled = get_scheduled_time_at(ts, now);

        let expected = normalize_ts(now + FIVE_SECONDS_IN_MILLISECOND);
        assert_eq!(scheduled, expected);
    }

    #[test]
    fn timestamp_equal_to_minimum_is_used() {
        let now = 1_000_000;
        let ts = now + FIVE_SECONDS_IN_MILLISECOND;

        let scheduled = get_scheduled_time_at(ts, now);

        assert_eq!(scheduled, normalize_ts(ts));
    }

    #[test]
    fn future_timestamp_is_used_directly() {
        let now = 1_000_000;
        let ts = now + 20_000;

        let scheduled = get_scheduled_time_at(ts, now);

        assert_eq!(scheduled, normalize_ts(ts));
    }

    #[test]
    fn scheduled_time_is_never_before_minimum() {
        let now = 1_000_000;

        for ts in (now - 10_000)..(now + 10_000) {
            let scheduled = get_scheduled_time_at(ts, now);
            assert!(
                scheduled >= now + FIVE_SECONDS_IN_MILLISECOND,
                "scheduled={} ts={}",
                scheduled,
                ts
            );
        }
    }

    #[test]
    fn scheduled_time_is_always_normalized() {
        let now = 1_000_000;

        for ts in (now - 10_000)..(now + 10_000) {
            let scheduled = get_scheduled_time_at(ts, now);
            assert_eq!(scheduled % 20, 0);
        }
    }
}
