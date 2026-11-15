//! Temporary "no limit" mode (e.g. for online lessons).
//!
//! While active the countdown is frozen: no time is used and nothing is
//! blocked. It ends by itself, can be cancelled from Telegram, and survives a
//! restart (the end time is stored in the database).

use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};

use crate::database;

const KEY: &str = "whitelist_until";

/// Longest allowed whitelist period in minutes
pub const MAX_MINUTES: i64 = 240;

/// Unix time at which the mode ends; 0 = not active
static UNTIL: AtomicI64 = AtomicI64::new(0);
/// Set when the mode runs out by itself, consumed by `take_just_ended`
static JUST_ENDED: AtomicBool = AtomicBool::new(false);

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Restore a still-running whitelist after a restart.
pub fn load_from_db() {
    let until = database::get_setting(KEY)
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(0);
    UNTIL.store(if until > now() { until } else { 0 }, Ordering::SeqCst);
}

/// Seconds left, 0 when not active.
pub fn remaining_seconds() -> i32 {
    let until = UNTIL.load(Ordering::SeqCst);
    if until == 0 {
        return 0;
    }
    let left = until - now();
    if left > 0 {
        left.min(i32::MAX as i64) as i32
    } else {
        // ran out: switch off exactly once
        if UNTIL.compare_exchange(until, 0, Ordering::SeqCst, Ordering::SeqCst).is_ok() {
            database::set_setting(KEY, "0");
            JUST_ENDED.store(true, Ordering::SeqCst);
        }
        0
    }
}

pub fn is_active() -> bool {
    remaining_seconds() > 0
}

/// True once after the mode ended on its own (not when cancelled).
pub fn take_just_ended() -> bool {
    JUST_ENDED.swap(false, Ordering::SeqCst)
}

/// Start (or restart) the mode for `minutes` (1..=MAX_MINUTES).
pub fn start(minutes: i64) {
    let minutes = minutes.clamp(1, MAX_MINUTES);
    let until = now() + minutes * 60;
    UNTIL.store(until, Ordering::SeqCst);
    JUST_ENDED.store(false, Ordering::SeqCst);
    database::set_setting(KEY, &until.to_string());
}

/// End the mode now. Returns whether it was active.
pub fn cancel() -> bool {
    let was_active = is_active();
    UNTIL.store(0, Ordering::SeqCst);
    JUST_ENDED.store(false, Ordering::SeqCst);
    database::set_setting(KEY, "0");
    was_active
}
