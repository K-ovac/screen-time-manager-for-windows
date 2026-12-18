//! Pure timer tick logic (mode, inactivity, pauses and limits).
//!
//! This module has no WinAPI calls so the full behaviour can be unit tested.

use crate::mode::Mode;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CountedMode {
    Personal,
    Learning,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TickInput {
    pub mode: Mode,
    pub whitelist_active: bool,
    pub manually_paused: bool,
    pub idle_paused: bool,
    pub idle_enabled: bool,
    pub idle_seconds: u32,
    pub idle_timeout_seconds: u32,
    /// Playing media counts as activity and prevents idle pausing.
    pub media_playing: bool,
    pub pause_duration_seconds: i32,
    pub max_pause_duration_seconds: i32,
    pub remaining_seconds: i32,
    pub learning_seconds_today: i32,
    /// Daily learning cap in seconds; 0 means no cap.
    pub learning_limit_seconds: i32,
    pub session_active_seconds: i32,
    pub warning1_seconds: i32,
    pub warning2_seconds: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TickOutput {
    pub manually_paused: bool,
    pub idle_paused: bool,
    pub pause_duration_seconds: i32,
    pub remaining_seconds: i32,
    pub learning_seconds_today: i32,
    pub session_active_seconds: i32,
    pub counted_mode: Option<CountedMode>,
    pub auto_resumed: bool,
    pub warning1_triggered: bool,
    pub warning2_triggered: bool,
    pub limit_just_reached: bool,
    pub limit_reached: bool,
}

#[cfg(test)]
impl TickInput {
    pub fn base(mode: Mode) -> Self {
        Self {
            mode,
            whitelist_active: false,
            manually_paused: false,
            idle_paused: false,
            idle_enabled: true,
            idle_seconds: 0,
            idle_timeout_seconds: 300,
            media_playing: false,
            pause_duration_seconds: 0,
            max_pause_duration_seconds: 1200,
            remaining_seconds: 3600,
            learning_seconds_today: 0,
            learning_limit_seconds: 0,
            session_active_seconds: 0,
            warning1_seconds: 600,
            warning2_seconds: 300,
        }
    }
}

/// Add minutes to a counter. A negative counter means "no timer" and starts fresh.
pub fn extended_seconds(current_seconds: i32, minutes: i32) -> i32 {
    let additional = minutes.max(0).saturating_mul(60);
    if current_seconds < 0 {
        additional
    } else {
        current_seconds.saturating_add(additional)
    }
}

/// Subtract minutes from a counter without going below zero.
pub fn reduced_seconds(current_seconds: i32, minutes: i32) -> i32 {
    let reduction = minutes.max(0).saturating_mul(60);
    current_seconds.saturating_sub(reduction).max(0)
}

/// Effective daily learning cap including today's bonus. 0 means no cap.
pub fn effective_learning_limit_seconds(base_limit_minutes: u32, bonus_seconds: i32) -> i32 {
    if base_limit_minutes == 0 {
        return 0;
    }
    let base_seconds = base_limit_minutes
        .saturating_mul(60)
        .min(i32::MAX as u32) as i32;
    base_seconds.saturating_add(bonus_seconds.max(0))
}

/// Advance the timer state by one second.
pub fn tick(input: &TickInput) -> TickOutput {
    let mut out = TickOutput {
        manually_paused: input.manually_paused,
        idle_paused: input.idle_paused,
        pause_duration_seconds: input.pause_duration_seconds,
        remaining_seconds: input.remaining_seconds,
        learning_seconds_today: input.learning_seconds_today,
        session_active_seconds: input.session_active_seconds,
        counted_mode: None,
        auto_resumed: false,
        warning1_triggered: false,
        warning2_triggered: false,
        limit_just_reached: false,
        limit_reached: false,
    };

    // Idle detection. Media playback counts as activity.
    let idle_detected = input.idle_enabled
        && !input.media_playing
        && input.idle_seconds >= input.idle_timeout_seconds;

    if idle_detected {
        if !out.manually_paused && !out.idle_paused {
            out.idle_paused = true;
        }
    } else if out.idle_paused {
        out.idle_paused = false;
    }

    if input.whitelist_active {
        // Lesson mode freezes both counters and the pause timer.
        return out;
    }

    if out.manually_paused {
        out.pause_duration_seconds += 1;
        if out.pause_duration_seconds >= input.max_pause_duration_seconds {
            out.auto_resumed = true;
            out.manually_paused = false;
            out.pause_duration_seconds = 0;
        }
        return out;
    }

    if out.idle_paused {
        return out;
    }

    match input.mode {
        Mode::Personal => {
            if input.remaining_seconds > 0 {
                let new_remaining = input.remaining_seconds - 1;
                out.remaining_seconds = new_remaining;
                out.session_active_seconds += 1;
                out.counted_mode = Some(CountedMode::Personal);
                out.warning1_triggered = new_remaining == input.warning1_seconds;
                out.warning2_triggered = new_remaining == input.warning2_seconds;
                if new_remaining == 0 {
                    out.limit_just_reached = true;
                }
            }
            out.limit_reached = out.remaining_seconds <= 0;
        }
        Mode::Learning => {
            let new_learning = input.learning_seconds_today + 1;
            out.learning_seconds_today = new_learning;
            out.session_active_seconds += 1;
            out.counted_mode = Some(CountedMode::Learning);

            if input.learning_limit_seconds > 0 {
                if input.learning_seconds_today < input.learning_limit_seconds
                    && new_learning >= input.learning_limit_seconds
                {
                    out.limit_just_reached = true;
                }
                out.limit_reached = new_learning >= input.learning_limit_seconds;
            }
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn personal_counts_down_and_session_time() {
        let mut input = TickInput::base(Mode::Personal);
        input.remaining_seconds = 100;
        let out = tick(&input);
        assert_eq!(out.remaining_seconds, 99);
        assert_eq!(out.session_active_seconds, 1);
        assert_eq!(out.counted_mode, Some(CountedMode::Personal));
        assert!(!out.limit_reached);
    }

    #[test]
    fn personal_stops_at_zero_and_reports_limit() {
        let mut input = TickInput::base(Mode::Personal);
        input.remaining_seconds = 1;
        let out = tick(&input);
        assert_eq!(out.remaining_seconds, 0);
        assert!(out.limit_just_reached);
        assert!(out.limit_reached);

        input.remaining_seconds = 0;
        let out = tick(&input);
        assert_eq!(out.remaining_seconds, 0);
        assert_eq!(out.counted_mode, None);
        assert!(!out.limit_just_reached);
        assert!(out.limit_reached);
    }

    #[test]
    fn personal_warnings_trigger_at_thresholds() {
        let mut input = TickInput::base(Mode::Personal);
        input.remaining_seconds = 601;
        input.warning1_seconds = 600;
        let out = tick(&input);
        assert!(out.warning1_triggered);
        assert!(!out.warning2_triggered);

        input.remaining_seconds = 301;
        input.warning2_seconds = 300;
        let out = tick(&input);
        assert!(out.warning2_triggered);
    }

    #[test]
    fn learning_counts_up_and_freezes_personal_time() {
        let mut input = TickInput::base(Mode::Learning);
        input.remaining_seconds = 500;
        input.learning_seconds_today = 10;
        input.learning_limit_seconds = 180 * 60;
        let out = tick(&input);
        assert_eq!(out.remaining_seconds, 500);
        assert_eq!(out.learning_seconds_today, 11);
        assert_eq!(out.session_active_seconds, 1);
        assert_eq!(out.counted_mode, Some(CountedMode::Learning));
        assert!(!out.limit_reached);
    }

    #[test]
    fn learning_cap_blocks_when_reached() {
        let mut input = TickInput::base(Mode::Learning);
        input.learning_seconds_today = 179;
        input.learning_limit_seconds = 180;
        let out = tick(&input);
        assert_eq!(out.learning_seconds_today, 180);
        assert!(out.limit_just_reached);
        assert!(out.limit_reached);

        input.learning_seconds_today = 180;
        let out = tick(&input);
        assert_eq!(out.learning_seconds_today, 181);
        assert!(!out.limit_just_reached);
        assert!(out.limit_reached);
    }

    #[test]
    fn learning_zero_cap_means_unlimited() {
        let mut input = TickInput::base(Mode::Learning);
        input.learning_seconds_today = 100_000;
        input.learning_limit_seconds = 0;
        let out = tick(&input);
        assert!(!out.limit_reached);
        assert!(!out.limit_just_reached);
    }

    #[test]
    fn whitelist_freezes_both_counters() {
        let mut input = TickInput::base(Mode::Personal);
        input.whitelist_active = true;
        input.remaining_seconds = 500;
        input.learning_seconds_today = 20;
        let out = tick(&input);
        assert_eq!(out.remaining_seconds, 500);
        assert_eq!(out.learning_seconds_today, 20);
        assert_eq!(out.counted_mode, None);
        assert!(!out.limit_reached);

        input.mode = Mode::Learning;
        let out = tick(&input);
        assert_eq!(out.learning_seconds_today, 20);
        assert_eq!(out.counted_mode, None);
    }

    #[test]
    fn manual_pause_freezes_counters_and_auto_resumes() {
        let mut input = TickInput::base(Mode::Personal);
        input.manually_paused = true;
        input.pause_duration_seconds = 5;
        input.max_pause_duration_seconds = 20;
        input.remaining_seconds = 500;
        let out = tick(&input);
        assert_eq!(out.remaining_seconds, 500);
        assert_eq!(out.pause_duration_seconds, 6);
        assert!(!out.auto_resumed);
        assert!(out.manually_paused);

        input.pause_duration_seconds = 19;
        let out = tick(&input);
        assert!(out.auto_resumed);
        assert!(!out.manually_paused);
        assert_eq!(out.pause_duration_seconds, 0);
        assert_eq!(out.counted_mode, None);
    }

    #[test]
    fn idle_pauses_and_resumes_on_activity() {
        let mut input = TickInput::base(Mode::Personal);
        input.idle_seconds = 300;
        input.idle_timeout_seconds = 300;
        let out = tick(&input);
        assert!(out.idle_paused);
        assert_eq!(out.remaining_seconds, 3600);
        assert_eq!(out.counted_mode, None);

        input.idle_paused = true;
        input.idle_seconds = 10;
        let out = tick(&input);
        assert!(!out.idle_paused);
        assert_eq!(out.remaining_seconds, 3599);
    }

    #[test]
    fn media_playback_prevents_idle_pause() {
        let mut input = TickInput::base(Mode::Learning);
        input.idle_seconds = 10_000;
        input.idle_timeout_seconds = 300;
        input.media_playing = true;
        let out = tick(&input);
        assert!(!out.idle_paused);
        assert_eq!(out.learning_seconds_today, 1);

        // Already idle-paused: media playback resumes the timer.
        input.idle_paused = true;
        let out = tick(&input);
        assert!(!out.idle_paused);
        assert_eq!(out.learning_seconds_today, 1);
    }

    #[test]
    fn disabled_idle_detection_never_pauses() {
        let mut input = TickInput::base(Mode::Personal);
        input.idle_enabled = false;
        input.idle_seconds = 10_000;
        let out = tick(&input);
        assert!(!out.idle_paused);
        assert_eq!(out.counted_mode, Some(CountedMode::Personal));
    }

    #[test]
    fn extension_and_reduction_clamp_at_zero() {
        assert_eq!(extended_seconds(-1, 15), 900);
        assert_eq!(extended_seconds(100, 30), 1900);
        assert_eq!(extended_seconds(100, 0), 100);

        assert_eq!(reduced_seconds(3_600, 30), 1_800);
        assert_eq!(reduced_seconds(100, 30), 0);
        assert_eq!(reduced_seconds(-1, 30), 0);
    }

    #[test]
    fn effective_learning_limit_includes_bonus() {
        assert_eq!(effective_learning_limit_seconds(180, 0), 180 * 60);
        assert_eq!(effective_learning_limit_seconds(180, 900), 180 * 60 + 900);
        assert_eq!(effective_learning_limit_seconds(180, -900), 180 * 60);
        // 0 minutes means no cap; a bonus must not turn it into a cap.
        assert_eq!(effective_learning_limit_seconds(0, 900), 0);
    }
}
