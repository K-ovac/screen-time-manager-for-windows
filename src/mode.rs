//! Learning / Personal mode state.
//!
//! The application always starts in Learning mode. The child may switch
//! modes without a passcode; switching to Personal notifies the parent via
//! Telegram when configured.

use std::sync::atomic::{AtomicU8, Ordering};

use crate::blocking::{LEARNING_BONUS_SECONDS, REMAINING_SECONDS};
use crate::mini_overlay::LEARNING_SECONDS_TODAY;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Learning,
    Personal,
}

impl Mode {
    pub fn key(self) -> &'static str {
        match self {
            Mode::Learning => "learning",
            Mode::Personal => "personal",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_lowercase().as_str() {
            "learning" | "learn" | "l" => Some(Mode::Learning),
            "personal" | "personal_time" | "p" => Some(Mode::Personal),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Mode::Learning => crate::i18n::t("mode.learning"),
            Mode::Personal => crate::i18n::t("mode.personal"),
        }
    }
}

const LEARNING: u8 = 0;
const PERSONAL: u8 = 1;

/// Default each launch: Learning mode.
static CURRENT_MODE: AtomicU8 = AtomicU8::new(LEARNING);

pub fn current() -> Mode {
    if CURRENT_MODE.load(Ordering::SeqCst) == PERSONAL {
        Mode::Personal
    } else {
        Mode::Learning
    }
}

pub fn set(mode: Mode) {
    CURRENT_MODE.store(
        match mode {
            Mode::Learning => LEARNING,
            Mode::Personal => PERSONAL,
        },
        Ordering::SeqCst,
    );
}

/// Effective daily learning cap in seconds including today's bonus (0 = no cap).
pub fn effective_learning_limit_seconds() -> i32 {
    let base_minutes = crate::database::get_learning_limit_minutes();
    let bonus = LEARNING_BONUS_SECONDS.load(Ordering::SeqCst).max(0);
    crate::tick::effective_learning_limit_seconds(base_minutes, bonus)
}

/// True when the active counter for `mode` has reached its limit.
pub fn is_limit_reached(mode: Mode) -> bool {
    match mode {
        Mode::Personal => REMAINING_SECONDS.load(Ordering::SeqCst) <= 0,
        Mode::Learning => {
            let limit_seconds = effective_learning_limit_seconds();
            limit_seconds > 0 && LEARNING_SECONDS_TODAY.load(Ordering::SeqCst) >= limit_seconds
        }
    }
}

/// Switch to `new_mode`. Returns true if the mode actually changed.
pub fn switch_to(new_mode: Mode) -> bool {
    if current() == new_mode {
        return false;
    }
    set(new_mode);

    // Update the overlay right away.
    unsafe {
        crate::mini_overlay::update_mini_overlay();
    }

    // Notify the parent when the child switches to personal time.
    if new_mode == Mode::Personal {
        crate::telegram::notify_mode_switched(new_mode);
    }

    // Keep the blocking overlay in sync with the newly active mode.
    if !crate::whitelist::is_active() {
        if is_limit_reached(new_mode) {
            let msg = crate::database::get_blocking_message();
            unsafe {
                crate::blocking::show_blocking_overlay(&msg);
            }
        } else if crate::blocking::is_blocking_active() {
            unsafe {
                crate::blocking::hide_blocking_overlay();
            }
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_mode_names() {
        assert_eq!(Mode::parse("learning"), Some(Mode::Learning));
        assert_eq!(Mode::parse(" PERSONAL "), Some(Mode::Personal));
        assert_eq!(Mode::parse("other"), None);
    }

    #[test]
    fn keys_match_mode() {
        assert_eq!(Mode::Learning.key(), "learning");
        assert_eq!(Mode::Personal.key(), "personal");
    }
}
