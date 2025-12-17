pub fn normalize_ts(ts: i64) -> i64 {
    ts + (20 - (ts % 20))
}