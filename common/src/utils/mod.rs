use chrono::{ Utc};

static FIVE_SECONDS_IN_MILLISECOND: i64 = 1000*5;

pub fn normalize_ts(ts: i64) -> i64 {
     ts + (20 - (ts % 20))
}

pub fn get_scheduled_time(ts: i64) -> i64 {
    let minimum_scheduled_time = Utc::now().timestamp_millis()+FIVE_SECONDS_IN_MILLISECOND;
    if ts < minimum_scheduled_time {
        return normalize_ts(minimum_scheduled_time)
    }
    normalize_ts(ts)
}