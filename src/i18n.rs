//! Internationalization (i18n) module for Screen Time Manager
//! Supports English (default) and German

use crate::database;
use windows::core::PCWSTR;

/// Convert a translated string to a Windows wide string (null-terminated Vec<u16>)
/// The returned Vec must be kept alive while the PCWSTR is in use
pub fn wide(key: &str) -> Vec<u16> {
    t(key).encode_utf16().chain(std::iter::once(0)).collect()
}

/// Convert a raw string to a Windows wide string
#[allow(dead_code)]
pub fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Get PCWSTR from a wide string Vec (helper for cleaner code)
#[allow(dead_code)]
pub fn pcwstr(wide: &[u16]) -> PCWSTR {
    PCWSTR(wide.as_ptr())
}

/// Supported languages
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Language {
    English,
    German,
    Russian,
}

impl Language {
    /// Get the language code (for storage)
    pub fn code(&self) -> &'static str {
        match self {
            Language::English => "en",
            Language::German => "de",
            Language::Russian => "ru",
        }
    }

    /// Create Language from code string
    pub fn from_code(code: &str) -> Self {
        match code {
            "de" => Language::German,
            "ru" => Language::Russian,
            _ => Language::English,
        }
    }

    /// Get the display name in the native language
    pub fn name(&self) -> &'static str {
        match self {
            Language::English => "English",
            Language::German => "Deutsch",
            Language::Russian => "Русский",
        }
    }

    /// Get all supported languages
    pub fn all() -> &'static [Language] {
        &[Language::English, Language::German, Language::Russian]
    }
}

/// Get the current language from settings
pub fn current() -> Language {
    Language::from_code(&database::get_setting("language").unwrap_or_default())
}

/// Set the current language
pub fn set_language(lang: Language) {
    database::set_setting("language", lang.code());
}

/// Main translation function - returns static string for the given key
pub fn t(key: &str) -> &'static str {
    match current() {
        Language::English => en(key),
        Language::German => de(key),
        Language::Russian => ru(key),
    }
}

/// Get weekday name by index (0 = Monday, 6 = Sunday)
pub fn weekday(index: usize) -> &'static str {
    const EN_DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
    const DE_DAYS: [&str; 7] = ["Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag", "Sonntag"];
    const RU_DAYS: [&str; 7] = ["Понедельник", "Вторник", "Среда", "Четверг", "Пятница", "Суббота", "Воскресенье"];

    let days = match current() {
        Language::English => &EN_DAYS,
        Language::German => &DE_DAYS,
        Language::Russian => &RU_DAYS,
    };
    days.get(index).unwrap_or(&"Unknown")
}

/// Get short weekday name by index (0 = Monday, 6 = Sunday)
#[allow(dead_code)]
pub fn weekday_short(index: usize) -> &'static str {
    const EN_DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    const DE_DAYS: [&str; 7] = ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"];
    const RU_DAYS: [&str; 7] = ["Пн", "Вт", "Ср", "Чт", "Пт", "Сб", "Вс"];

    let days = match current() {
        Language::English => &EN_DAYS,
        Language::German => &DE_DAYS,
        Language::Russian => &RU_DAYS,
    };
    days.get(index).unwrap_or(&"?")
}

// ============================================================================
// English strings
// ============================================================================

fn en(key: &str) -> &'static str {
    match key {
        // ----- Window Titles -----
        "window.settings" => "Screen Time Settings",
        "window.passcode" => "Enter Passcode",
        "window.stats" => "Today's Stats",
        "window.blocking" => "Screen Time - Time's Up!",
        "window.about" => "About",

        // ----- Settings Dialog - Section Titles -----
        "settings.daily_limits" => "Daily Time Limits (minutes)",
        "settings.warning1" => "First Warning",
        "settings.warning2" => "Second Warning",
        "settings.blocking_message" => "Blocking Screen Message",
        "settings.passcode" => "Change Passcode (leave blank to keep)",
        "settings.telegram" => "Telegram Bot",
        "settings.lock_screen" => "Lock Screen",
        "settings.idle" => "Idle Detection",
        "settings.language" => "Language",

        // ----- Settings Dialog - Labels -----
        "settings.minutes_before" => "Minutes before:",
        "settings.message" => "Message:",
        "settings.current" => "Current:",
        "settings.new" => "New:",
        "settings.confirm" => "Confirm:",
        "settings.enable_telegram" => "Enable Telegram Bot",
        "settings.bot_token" => "Bot Token:",
        "settings.chat_id" => "Chat ID:",
        "settings.setup_wizard" => "Setup Wizard...",
        "settings.shutdown_timeout" => "Shutdown timeout:",
        "settings.auto_pause_idle" => "Auto-pause when idle",
        "settings.idle_timeout" => "Idle timeout (min):",

        // ----- Settings Dialog - Buttons -----
        "button.save" => "Save",
        "button.cancel" => "Cancel",
        "button.ok" => "OK",
        "button.close" => "Close",
        "button.reset_timer" => "Reset Timer",

        // ----- Settings Dialog - Messages -----
        "settings.error.current_incorrect" => "Current passcode is incorrect!",
        "settings.error.passcode_length" => "New passcode must be exactly 4 digits!",
        "settings.error.passcode_mismatch" => "New passcode and confirmation do not match!",
        "settings.success.saved" => "Settings saved successfully!",
        "settings.error" => "Error",
        "settings.success" => "Settings",

        // ----- Passcode Dialog -----
        "passcode.subtitle" => "Enter 4-digit code to continue",
        "passcode.incorrect" => "Incorrect passcode",

        // ----- Stats Dialog -----
        "stats.title" => "Today's Statistics",
        "stats.day" => "Day:",
        "stats.daily_limit" => "Daily Limit:",
        "stats.time_used" => "Time Used:",
        "stats.time_remaining" => "Time Remaining:",
        "stats.pause_mode" => "Pause Mode",
        "stats.pause_used" => "Pause Used:",
        "stats.pause_remaining" => "Pause Remaining:",
        "stats.pauses_today" => "Pauses Today:",
        "stats.log" => "Log:",
        "stats.pause_disabled" => "Pause feature is disabled",
        "stats.timer_reset" => "Timer has been reset to the daily limit.",
        "stats.timer_reset_title" => "Timer Reset",

        // ----- Tray Menu -----
        "tray.tooltip" => "Screen Time Manager",
        "tray.stats" => "Today's Stats...",
        "tray.settings" => "Settings...",
        "tray.extend_15" => "Extend +15 min",
        "tray.extend_45" => "Extend +45 min",
        "tray.resume" => "Resume Timer",
        "tray.pause_idle" => "Pause (Idle paused)",
        "tray.pause_disabled" => "Pause (Disabled)",
        "tray.pause_budget_used" => "Pause (Budget used)",
        "tray.pause_time_low" => "Pause (Time too low)",
        "tray.idle_paused" => "Idle: Paused",
        "tray.show_warning" => "Show Warning (5s)",
        "tray.show_blocking" => "Show Blocking Overlay",
        "tray.about" => "About",
        "tray.quit" => "Quit",

        // ----- Blocking Screen -----
        "blocking.times_up" => "Time's Up!",
        "blocking.limit_reached" => "Screen time limit reached",
        "blocking.extend_label" => "Extend time (requires passcode):",
        "blocking.passcode_label" => "Enter passcode to unlock:",
        "blocking.incorrect" => "Incorrect passcode!",
        "blocking.shutdown_in" => "Shutdown in:",
        "blocking.shutdown_now" => "SHUTDOWN IN:",
        "blocking.time_exceeded" => "Time limit exceeded",
        "blocking.extend_15" => "+15 min",
        "blocking.extend_30" => "+30 min",
        "blocking.extend_60" => "+60 min",
        "blocking.unlock" => "Unlock",
        "blocking.shutdown" => "Shut Down",
        "blocking.confirm_shutdown" => "Are you sure you want to shut down the computer?",
        "blocking.confirm_title" => "Confirm Shutdown",
        "blocking.screen_locked" => "Screen Locked",

        // ----- About Dialog -----
        "about.text" => "Screen Time Manager v1.0.40\n\nA parental control application for managing screen time.\n\n(c) Simon Pamies",

        // ----- Pause Reasons -----
        "pause.disabled" => "Pause feature is disabled",
        "pause.budget_exhausted" => "Daily pause budget exhausted",
        "pause.cooldown" => "Cooldown active",
        "pause.min_active" => "Need more active time",
        "pause.time_too_low" => "Time is too low to pause",

        // ----- Telegram Bot - Command Descriptions -----
        "tg.cmd.start" => "Start the bot",
        "tg.cmd.status" => "Show remaining time and status",
        "tg.cmd.time" => "Quick time check",
        "tg.cmd.extend" => "Extend time by minutes (e.g., /extend 30)",
        "tg.cmd.reduce" => "Reduce time by minutes (e.g., /reduce 30)",
        "tg.cmd.pause" => "Pause the timer",
        "tg.cmd.resume" => "Resume the timer",
        "tg.cmd.history" => "Show today's pause activity",
        "tg.cmd.msg" => "Show a message on screen (e.g., /msg Do your homework!)",
        "tg.cmd.lock" => "Lock the screen",
        "tg.cmd.stop" => "Lock the screen (alias)",
        "tg.cmd.reset" => "Reset timer to daily limit",
        "tg.cmd.e30" => "Extend by 30 minutes",
        "tg.cmd.e60" => "Extend by 60 minutes",
        "tg.cmd.e120" => "Extend by 120 minutes",
        "tg.cmd.chatid" => "Get your chat ID for setup",
        "tg.cmd.help" => "Show this help message",

        // ----- Telegram Bot - Responses -----
        "tg.status.header" => "Screen Time Status",
        "tg.status.remaining" => "Remaining:",
        "tg.status.paused" => "Paused:",
        "tg.status.pause_budget" => "Pause budget:",
        "tg.status.yes" => "Yes",
        "tg.status.no" => "No",
        "tg.status.idle" => "Yes (idle)",

        "tg.extend.specify_positive" => "Please specify a positive number of minutes",
        "tg.extend.max_120" => "Maximum extension is 120 minutes",
        "tg.extend.success" => "Extended by {} minutes\nNew remaining:",
        "tg.extend.success_learning" => "✅ Learning limit extended by {} minutes",
        "tg.extend.success_personal" => "✅ Personal time extended by {} minutes\nNew remaining:",
        "tg.extend.new_learning_limit" => "New learning limit today:",
        "tg.extend.learning_remaining" => "Learning time left today:",
        "tg.extend.no_cap" => "No cap",
        "tg.extend.lock_lifted" => "Learning cap was reached - lock lifted.",

        "tg.reduce.specify_positive" => "Please specify a positive number of minutes",
        "tg.reduce.max_120" => "Maximum reduction is 120 minutes",
        "tg.reduce.not_enough" => "Cannot reduce - not enough time remaining",
        "tg.reduce.success" => "Reduced by {} minutes\nNew remaining:",
        "tg.reduce.success_learning" => "⏬ Learning bonus reduced by {} minutes",
        "tg.reduce.success_personal" => "⏬ Personal time reduced by {} minutes\nNew remaining:",
        "tg.reduce.bonus_left" => "Learning bonus left:",
        "tg.reduce.new_learning_limit" => "New learning limit today:",
        "tg.reduce.no_learning_bonus" => "Cannot reduce - no learning bonus left today",

        "tg.pause.already_paused" => "Timer is already paused. Use /resume to continue.",
        "tg.pause.idle_paused" => "Timer is already paused (idle). It will resume automatically when input is detected.",
        "tg.pause.success" => "Timer paused",
        "tg.pause.failed" => "Timer was not paused (unexpected state)",
        "tg.pause.cannot" => "Cannot pause:",

        "tg.resume.idle_auto" => "Timer is idle-paused. It will resume automatically when input is detected.",
        "tg.resume.not_paused" => "Timer is not paused",
        "tg.resume.success" => "Timer resumed",
        "tg.resume.failed" => "Timer is still paused (unexpected state)",
        "tg.resume.cannot" => "Cannot resume:",

        "tg.history.header" => "Today's Activity",
        "tg.history.uptime" => "Uptime:",
        "tg.history.pause_used" => "Pause used:",
        "tg.history.no_events" => "No pause events today",

        "tg.msg.provide" => "Please provide a message, e.g. /msg Do your homework!",
        "tg.msg.shown" => "Message shown:",

        "tg.reset.success" => "Timer reset to daily limit",
        "tg.reset.remaining" => "Remaining:",

        "tg.lock.success" => "Screen locked",

        "tg.error.unknown_cmd" => "Unknown command. Use /help to see available commands.",
        "tg.error.unauthorized" => "Unauthorized. This bot is configured for a specific user.",
        "tg.error.no_admin" => "No admin configured. Please set your chat ID in settings.",
        "tg.chatid.your_id" => "Your chat ID is:",

        "tg.notify.started" => "Screen Time Manager started",
        "tg.notify.shutdown" => "Screen Time Manager is shutting down",

        // ----- Telegram Setup Wizard -----
        "wizard.title" => "Telegram Setup Wizard",
        "wizard.step" => "Step",
        "wizard.of" => "of",
        "wizard.next" => "Next",
        "wizard.back" => "Back",
        "wizard.finish" => "Finish",
        "wizard.cancel" => "Cancel",
        "wizard.skip" => "Skip",

        // Step 1: Welcome
        "wizard.welcome.title" => "Remote Control via Telegram",
        "wizard.welcome.desc1" => "Control Screen Time Manager from your phone!",
        "wizard.welcome.desc2" => "With Telegram you can:",
        "wizard.welcome.feature1" => "Check remaining time",
        "wizard.welcome.feature2" => "Extend or reduce time remotely",
        "wizard.welcome.feature3" => "Lock the screen instantly",
        "wizard.welcome.feature4" => "Receive notifications",
        "wizard.welcome.ready" => "Let's set it up in 3 easy steps!",

        // Step 2: Create Bot
        "wizard.bot.title" => "Create Your Bot",
        "wizard.bot.step1" => "1. Open Telegram on your phone",
        "wizard.bot.step2" => "2. Search for  @BotFather",
        "wizard.bot.step3" => "3. Send the message:  /newbot",
        "wizard.bot.step4" => "4. Choose a name (e.g. \"My Screen Time\")",
        "wizard.bot.step5" => "5. Choose a username ending in 'bot'",
        "wizard.bot.step6" => "6. BotFather will give you a token - copy it!",
        "wizard.bot.hint" => "The token looks like: 123456789:ABCdef...",

        // Step 3: Enter Token
        "wizard.token.title" => "Enter Your Bot Token",
        "wizard.token.label" => "Paste the token from BotFather:",
        "wizard.token.placeholder" => "123456789:ABCdefGHI...",
        "wizard.token.invalid" => "This doesn't look like a valid token",
        "wizard.token.valid" => "Token looks good!",

        // Step 4: Connect
        "wizard.connect.title" => "Connect to Your Bot",
        "wizard.connect.step1" => "1. Open Telegram",
        "wizard.connect.step2" => "2. Search for your new bot",
        "wizard.connect.step3" => "3. Press START or send any message",
        "wizard.connect.waiting" => "Waiting for your message...",
        "wizard.connect.detected" => "Connection detected!",
        "wizard.connect.chatid" => "Your Chat ID:",

        // Step 5: Success
        "wizard.success.title" => "Setup Complete!",
        "wizard.success.desc" => "Your Telegram bot is ready to use.",
        "wizard.success.test" => "A test message was sent to your phone.",
        "wizard.success.commands" => "Try these commands in Telegram:",
        "wizard.success.cmd1" => "/status - Check remaining time",
        "wizard.success.cmd2" => "/extend 30 - Add 30 minutes",
        "wizard.success.cmd3" => "/lock - Lock the screen",
        "wizard.success.cmd4" => "/help - See all commands",

        // ----- Offline codes, lesson mode, Telegram buttons (new) -----
        "settings.all_days_monday" => "All days = Monday",
        "settings.offline_codes" => "Offline codes...",
        "offline.title" => "Offline codes",
        "offline.info" => "No internet or Telegram? Add this key to an authenticator app (Google Authenticator, Aegis, 2FAS, ...) as a time-based key: 6 digits, 30 s, SHA-1:\n\n{}\n\nOn the lock screen the child types the current 6-digit code instead of the passcode. Every code works only once.\n\nCreate a new key? The old one will stop working.",
        "offline.new_key" => "New key:\n\n{}\n\nAdd it to the authenticator app and delete the old entry.",
        "offline.error" => "The secret key could not be created.",
        "tg.today.header" => "Today",
        "tg.today.limit" => "Limit today:",
        "tg.today.used" => "Used:",
        "tg.today.lesson" => "Lesson mode left:",
        "tg.wl.usage" => "Usage: /whitelist 60 (minutes, max 240) or /whitelist off",
        "tg.wl.started" => "Lesson mode on for {} min. The timer is frozen.",
        "tg.wl.cancelled" => "Lesson mode ended. The timer runs again.",
        "tg.wl.not_active" => "Lesson mode is not active.",
        "tg.wl.max" => "The maximum is 240 minutes.",
        "tg.menu.title" => "Choose an action:",
        "tg.btn.today" => "📊 Today",
        "tg.btn.lock" => "🔒 Lock now",
        "tg.btn.pause" => "⏸ Pause",
        "tg.btn.resume" => "▶️ Resume",
        "tg.btn.lesson60" => "📚 Lesson 60 min",
        "tg.btn.lesson120" => "📚 Lesson 120 min",
        "tg.btn.lesson_off" => "⛔ End lesson",

        // ----- Learning / Personal modes -----
        "overlay.learning" => "Learning",
        "mode.learning" => "Learning",
        "mode.personal" => "Personal Time",
        "banner.learning_mode" => "Learning mode enabled. Switch to personal time for entertainment.",
        "banner.personal_button" => "Personal Time",
        "tray.mode_learning" => "Mode: Learning",
        "tray.mode_personal" => "Mode: Personal Time",
        "settings.learning" => "Learning Mode",
        "settings.learning_limit" => "Daily learning limit (min, 0 = no cap):",
        "settings.notify_mode_switch" => "Notify when switching to personal time",
        "stats.mode" => "Mode:",
        "stats.personal_time" => "Personal time:",
        "stats.learning_time" => "Learning time:",
        "tg.cmd.mode" => "View or switch mode: /mode [learning|personal]",
        "tg.mode.current" => "Current mode:",
        "tg.mode.usage" => "Usage: /mode or /mode learning|personal",
        "tg.mode.switched" => "Mode switched to: {}",
        "tg.mode.already" => "Mode is already: {}",
        "tg.notify.mode_personal" => "Mode switched to Personal Time",
        "tg.status.mode" => "Mode:",
        "tg.status.learning_today" => "Learning today:",
        "tg.today.mode" => "Mode:",
        "tg.today.learning" => "Learning today:",
        "tg.history.by_mode" => "Time by mode:",
        "tg.history.personal" => "Personal:",
        "tg.history.learning" => "Learning:",
        "tg.btn.learning" => "📚 Learning",
        "tg.btn.personal" => "🎮 Personal",

        // Fallback - return empty string for unknown keys (should not happen in practice)
        _ => "",
    }
}

// ============================================================================
// German strings
// ============================================================================

fn de(key: &str) -> &'static str {
    match key {
        // ----- Window Titles -----
        "window.settings" => "Bildschirmzeit Einstellungen",
        "window.passcode" => "Code eingeben",
        "window.stats" => "Heutige Statistik",
        "window.blocking" => "Bildschirmzeit - Zeit abgelaufen!",
        "window.about" => "Info",

        // ----- Settings Dialog - Section Titles -----
        "settings.daily_limits" => "Tägliche Zeitlimits (Minuten)",
        "settings.warning1" => "Erste Warnung",
        "settings.warning2" => "Zweite Warnung",
        "settings.blocking_message" => "Sperrbildschirm-Nachricht",
        "settings.passcode" => "Code ändern (leer lassen zum Behalten)",
        "settings.telegram" => "Telegram Bot",
        "settings.lock_screen" => "Bildschirmsperre",
        "settings.idle" => "Leerlauferkennung",
        "settings.language" => "Sprache",

        // ----- Settings Dialog - Labels -----
        "settings.minutes_before" => "Minuten vorher:",
        "settings.message" => "Nachricht:",
        "settings.current" => "Aktuell:",
        "settings.new" => "Neu:",
        "settings.confirm" => "Bestätigen:",
        "settings.enable_telegram" => "Telegram Bot aktivieren",
        "settings.bot_token" => "Bot Token:",
        "settings.chat_id" => "Chat ID:",
        "settings.setup_wizard" => "Einrichtungsassistent...",
        "settings.shutdown_timeout" => "Abschaltzeit:",
        "settings.auto_pause_idle" => "Auto-Pause bei Leerlauf",
        "settings.idle_timeout" => "Leerlaufzeit (Min):",

        // ----- Settings Dialog - Buttons -----
        "button.save" => "Speichern",
        "button.cancel" => "Abbrechen",
        "button.ok" => "OK",
        "button.close" => "Schließen",
        "button.reset_timer" => "Timer zurücksetzen",

        // ----- Settings Dialog - Messages -----
        "settings.error.current_incorrect" => "Aktueller Code ist falsch!",
        "settings.error.passcode_length" => "Neuer Code muss genau 4 Ziffern haben!",
        "settings.error.passcode_mismatch" => "Neuer Code und Bestätigung stimmen nicht überein!",
        "settings.success.saved" => "Einstellungen erfolgreich gespeichert!",
        "settings.error" => "Fehler",
        "settings.success" => "Einstellungen",

        // ----- Passcode Dialog -----
        "passcode.subtitle" => "4-stelligen Code eingeben",
        "passcode.incorrect" => "Falscher Code",

        // ----- Stats Dialog -----
        "stats.title" => "Heutige Statistik",
        "stats.day" => "Tag:",
        "stats.daily_limit" => "Tageslimit:",
        "stats.time_used" => "Zeit genutzt:",
        "stats.time_remaining" => "Zeit verbleibend:",
        "stats.pause_mode" => "Pause-Modus",
        "stats.pause_used" => "Pause genutzt:",
        "stats.pause_remaining" => "Pause verbleibend:",
        "stats.pauses_today" => "Pausen heute:",
        "stats.log" => "Protokoll:",
        "stats.pause_disabled" => "Pause-Funktion ist deaktiviert",
        "stats.timer_reset" => "Timer wurde auf das Tageslimit zurückgesetzt.",
        "stats.timer_reset_title" => "Timer zurückgesetzt",

        // ----- Tray Menu -----
        "tray.tooltip" => "Bildschirmzeit Manager",
        "tray.stats" => "Heutige Statistik...",
        "tray.settings" => "Einstellungen...",
        "tray.extend_15" => "+15 Min verlängern",
        "tray.extend_45" => "+45 Min verlängern",
        "tray.resume" => "Timer fortsetzen",
        "tray.pause_idle" => "Pause (Leerlauf)",
        "tray.pause_disabled" => "Pause (Deaktiviert)",
        "tray.pause_budget_used" => "Pause (Budget aufgebraucht)",
        "tray.pause_time_low" => "Pause (Zeit zu niedrig)",
        "tray.idle_paused" => "Leerlauf: Pausiert",
        "tray.show_warning" => "Warnung anzeigen (5s)",
        "tray.show_blocking" => "Sperrbildschirm anzeigen",
        "tray.about" => "Info",
        "tray.quit" => "Beenden",

        // ----- Blocking Screen -----
        "blocking.times_up" => "Zeit abgelaufen!",
        "blocking.limit_reached" => "Bildschirmzeit-Limit erreicht",
        "blocking.extend_label" => "Zeit verlängern (Code erforderlich):",
        "blocking.passcode_label" => "Code zum Entsperren eingeben:",
        "blocking.incorrect" => "Falscher Code!",
        "blocking.shutdown_in" => "Herunterfahren in:",
        "blocking.shutdown_now" => "HERUNTERFAHREN IN:",
        "blocking.time_exceeded" => "Zeitlimit überschritten",
        "blocking.extend_15" => "+15 Min",
        "blocking.extend_30" => "+30 Min",
        "blocking.extend_60" => "+60 Min",
        "blocking.unlock" => "Entsperren",
        "blocking.shutdown" => "Herunterfahren",
        "blocking.confirm_shutdown" => "Möchten Sie den Computer wirklich herunterfahren?",
        "blocking.confirm_title" => "Herunterfahren bestätigen",
        "blocking.screen_locked" => "Bildschirm gesperrt",

        // ----- About Dialog -----
        "about.text" => "Bildschirmzeit Manager v1.0.40\n\nEine Kindersicherungs-App zur Verwaltung der Bildschirmzeit.\n\n(c) Simon Pamies",

        // ----- Pause Reasons -----
        "pause.disabled" => "Pause-Funktion ist deaktiviert",
        "pause.budget_exhausted" => "Tägliches Pause-Budget aufgebraucht",
        "pause.cooldown" => "Abklingzeit aktiv",
        "pause.min_active" => "Mehr aktive Zeit erforderlich",
        "pause.time_too_low" => "Zeit zu niedrig für Pause",

        // ----- Telegram Bot - Command Descriptions -----
        "tg.cmd.start" => "Bot starten",
        "tg.cmd.status" => "Verbleibende Zeit und Status anzeigen",
        "tg.cmd.time" => "Schnelle Zeitabfrage",
        "tg.cmd.extend" => "Zeit verlängern (z.B. /extend 30)",
        "tg.cmd.reduce" => "Zeit verringern (z.B. /reduce 30)",
        "tg.cmd.pause" => "Timer pausieren",
        "tg.cmd.resume" => "Timer fortsetzen",
        "tg.cmd.history" => "Heutige Pause-Aktivität anzeigen",
        "tg.cmd.msg" => "Nachricht anzeigen (z.B. /msg Mach deine Hausaufgaben!)",
        "tg.cmd.lock" => "Bildschirm sperren",
        "tg.cmd.stop" => "Bildschirm sperren (Alias)",
        "tg.cmd.reset" => "Timer auf Tageslimit zurücksetzen",
        "tg.cmd.e30" => "Um 30 Minuten verlängern",
        "tg.cmd.e60" => "Um 60 Minuten verlängern",
        "tg.cmd.e120" => "Um 120 Minuten verlängern",
        "tg.cmd.chatid" => "Chat-ID für Einrichtung abrufen",
        "tg.cmd.help" => "Diese Hilfe anzeigen",

        // ----- Telegram Bot - Responses -----
        "tg.status.header" => "Bildschirmzeit Status",
        "tg.status.remaining" => "Verbleibend:",
        "tg.status.paused" => "Pausiert:",
        "tg.status.pause_budget" => "Pause-Budget:",
        "tg.status.yes" => "Ja",
        "tg.status.no" => "Nein",
        "tg.status.idle" => "Ja (Leerlauf)",

        "tg.extend.specify_positive" => "Bitte geben Sie eine positive Minutenzahl an",
        "tg.extend.max_120" => "Maximale Verlängerung ist 120 Minuten",
        "tg.extend.success" => "Um {} Minuten verlängert\nNeu verbleibend:",
        "tg.extend.success_learning" => "✅ Lernlimit um {} Minuten verlängert",
        "tg.extend.success_personal" => "✅ Freizeit um {} Minuten verlängert\nNeu verbleibend:",
        "tg.extend.new_learning_limit" => "Neues Lernlimit heute:",
        "tg.extend.learning_remaining" => "Lernzeit heute übrig:",
        "tg.extend.no_cap" => "Kein Limit",
        "tg.extend.lock_lifted" => "Lernlimit war erreicht - Sperre aufgehoben.",

        "tg.reduce.specify_positive" => "Bitte geben Sie eine positive Minutenzahl an",
        "tg.reduce.max_120" => "Maximale Verringerung ist 120 Minuten",
        "tg.reduce.not_enough" => "Kann nicht verringern - nicht genug Zeit verbleibend",
        "tg.reduce.success" => "Um {} Minuten verringert\nNeu verbleibend:",
        "tg.reduce.success_learning" => "⏬ Lernbonus um {} Minuten verringert",
        "tg.reduce.success_personal" => "⏬ Freizeit um {} Minuten verringert\nNeu verbleibend:",
        "tg.reduce.bonus_left" => "Lernbonus übrig:",
        "tg.reduce.new_learning_limit" => "Neues Lernlimit heute:",
        "tg.reduce.no_learning_bonus" => "Kann nicht verringern - heute kein Lernbonus mehr übrig",

        "tg.pause.already_paused" => "Timer ist bereits pausiert. Verwenden Sie /resume zum Fortsetzen.",
        "tg.pause.idle_paused" => "Timer ist bereits pausiert (Leerlauf). Er wird automatisch fortgesetzt, wenn Eingabe erkannt wird.",
        "tg.pause.success" => "Timer pausiert",
        "tg.pause.failed" => "Timer wurde nicht pausiert (unerwarteter Zustand)",
        "tg.pause.cannot" => "Kann nicht pausieren:",

        "tg.resume.idle_auto" => "Timer ist im Leerlauf pausiert. Er wird automatisch fortgesetzt, wenn Eingabe erkannt wird.",
        "tg.resume.not_paused" => "Timer ist nicht pausiert",
        "tg.resume.success" => "Timer fortgesetzt",
        "tg.resume.failed" => "Timer ist noch pausiert (unerwarteter Zustand)",
        "tg.resume.cannot" => "Kann nicht fortsetzen:",

        "tg.history.header" => "Heutige Aktivität",
        "tg.history.uptime" => "Laufzeit:",
        "tg.history.pause_used" => "Pause genutzt:",
        "tg.history.no_events" => "Keine Pause-Ereignisse heute",

        "tg.msg.provide" => "Bitte geben Sie eine Nachricht an, z.B. /msg Mach deine Hausaufgaben!",
        "tg.msg.shown" => "Nachricht angezeigt:",

        "tg.reset.success" => "Timer auf Tageslimit zurückgesetzt",
        "tg.reset.remaining" => "Verbleibend:",

        "tg.lock.success" => "Bildschirm gesperrt",

        "tg.error.unknown_cmd" => "Unbekannter Befehl. Verwenden Sie /help für verfügbare Befehle.",
        "tg.error.unauthorized" => "Nicht autorisiert. Dieser Bot ist für einen bestimmten Benutzer konfiguriert.",
        "tg.error.no_admin" => "Kein Admin konfiguriert. Bitte setzen Sie Ihre Chat-ID in den Einstellungen.",
        "tg.chatid.your_id" => "Ihre Chat-ID ist:",

        "tg.notify.started" => "Bildschirmzeit Manager gestartet",
        "tg.notify.shutdown" => "Bildschirmzeit Manager wird heruntergefahren",

        // ----- Telegram Setup Wizard -----
        "wizard.title" => "Telegram Einrichtungsassistent",
        "wizard.step" => "Schritt",
        "wizard.of" => "von",
        "wizard.next" => "Weiter",
        "wizard.back" => "Zurück",
        "wizard.finish" => "Fertig",
        "wizard.cancel" => "Abbrechen",
        "wizard.skip" => "Überspringen",

        // Step 1: Welcome
        "wizard.welcome.title" => "Fernsteuerung via Telegram",
        "wizard.welcome.desc1" => "Steuern Sie den Bildschirmzeit Manager vom Handy!",
        "wizard.welcome.desc2" => "Mit Telegram können Sie:",
        "wizard.welcome.feature1" => "Verbleibende Zeit prüfen",
        "wizard.welcome.feature2" => "Zeit ferngesteuert verlängern oder verkürzen",
        "wizard.welcome.feature3" => "Bildschirm sofort sperren",
        "wizard.welcome.feature4" => "Benachrichtigungen erhalten",
        "wizard.welcome.ready" => "Richten wir es in 3 einfachen Schritten ein!",

        // Step 2: Create Bot
        "wizard.bot.title" => "Erstellen Sie Ihren Bot",
        "wizard.bot.step1" => "1. Öffnen Sie Telegram auf Ihrem Handy",
        "wizard.bot.step2" => "2. Suchen Sie nach  @BotFather",
        "wizard.bot.step3" => "3. Senden Sie die Nachricht:  /newbot",
        "wizard.bot.step4" => "4. Wählen Sie einen Namen (z.B. \"Meine Bildschirmzeit\")",
        "wizard.bot.step5" => "5. Wählen Sie einen Benutzernamen mit 'bot' am Ende",
        "wizard.bot.step6" => "6. BotFather gibt Ihnen einen Token - kopieren Sie ihn!",
        "wizard.bot.hint" => "Der Token sieht so aus: 123456789:ABCdef...",

        // Step 3: Enter Token
        "wizard.token.title" => "Bot-Token eingeben",
        "wizard.token.label" => "Fügen Sie den Token von BotFather ein:",
        "wizard.token.placeholder" => "123456789:ABCdefGHI...",
        "wizard.token.invalid" => "Das sieht nicht wie ein gültiger Token aus",
        "wizard.token.valid" => "Token sieht gut aus!",

        // Step 4: Connect
        "wizard.connect.title" => "Mit Ihrem Bot verbinden",
        "wizard.connect.step1" => "1. Öffnen Sie Telegram",
        "wizard.connect.step2" => "2. Suchen Sie nach Ihrem neuen Bot",
        "wizard.connect.step3" => "3. Drücken Sie START oder senden Sie eine Nachricht",
        "wizard.connect.waiting" => "Warte auf Ihre Nachricht...",
        "wizard.connect.detected" => "Verbindung erkannt!",
        "wizard.connect.chatid" => "Ihre Chat-ID:",

        // Step 5: Success
        "wizard.success.title" => "Einrichtung abgeschlossen!",
        "wizard.success.desc" => "Ihr Telegram-Bot ist einsatzbereit.",
        "wizard.success.test" => "Eine Testnachricht wurde an Ihr Handy gesendet.",
        "wizard.success.commands" => "Probieren Sie diese Befehle in Telegram:",
        "wizard.success.cmd1" => "/status - Verbleibende Zeit prüfen",
        "wizard.success.cmd2" => "/extend 30 - 30 Minuten hinzufügen",
        "wizard.success.cmd3" => "/lock - Bildschirm sperren",
        "wizard.success.cmd4" => "/help - Alle Befehle anzeigen",

        // ----- Offline codes, lesson mode, Telegram buttons (new) -----
        "settings.all_days_monday" => "Alle Tage wie Mo",
        "settings.offline_codes" => "Offline-Codes...",
        "offline.title" => "Offline-Codes",
        "offline.info" => "Kein Internet oder Telegram? Füge diesen Schlüssel in eine Authenticator-App ein (Google Authenticator, Aegis, 2FAS, ...): zeitbasiert, 6 Ziffern, 30 s, SHA-1:\n\n{}\n\nAuf dem Sperrbildschirm gibt das Kind den aktuellen 6-stelligen Code statt des Passcodes ein. Jeder Code gilt nur einmal.\n\nNeuen Schlüssel erzeugen? Der alte funktioniert dann nicht mehr.",
        "offline.new_key" => "Neuer Schlüssel:\n\n{}\n\nFüge ihn in die Authenticator-App ein und lösche den alten Eintrag.",
        "offline.error" => "Der Schlüssel konnte nicht erzeugt werden.",
        "tg.today.header" => "Heute",
        "tg.today.limit" => "Limit heute:",
        "tg.today.used" => "Verbraucht:",
        "tg.today.lesson" => "Unterrichtsmodus noch:",
        "tg.wl.usage" => "Verwendung: /whitelist 60 (Minuten, max. 240) oder /whitelist off",
        "tg.wl.started" => "Unterrichtsmodus für {} Min. aktiv. Der Timer steht.",
        "tg.wl.cancelled" => "Unterrichtsmodus beendet. Der Timer läuft wieder.",
        "tg.wl.not_active" => "Unterrichtsmodus ist nicht aktiv.",
        "tg.wl.max" => "Das Maximum sind 240 Minuten.",
        "tg.menu.title" => "Aktion wählen:",
        "tg.btn.today" => "📊 Heute",
        "tg.btn.lock" => "🔒 Jetzt sperren",
        "tg.btn.pause" => "⏸ Pause",
        "tg.btn.resume" => "▶️ Weiter",
        "tg.btn.lesson60" => "📚 Unterricht 60 Min",
        "tg.btn.lesson120" => "📚 Unterricht 120 Min",
        "tg.btn.lesson_off" => "⛔ Unterricht beenden",

        // ----- Learning / Personal modes -----
        "overlay.learning" => "Lernen",
        "mode.learning" => "Lernen",
        "mode.personal" => "Freizeit",
        "banner.learning_mode" => "Lernmodus aktiviert. Wechsle für Unterhaltung in die Freizeit.",
        "banner.personal_button" => "Freizeit",
        "tray.mode_learning" => "Modus: Lernen",
        "tray.mode_personal" => "Modus: Freizeit",
        "settings.learning" => "Lernmodus",
        "settings.learning_limit" => "Tägliches Lernlimit (Min, 0 = kein Limit):",
        "settings.notify_mode_switch" => "Benachrichtigung beim Wechsel in die Freizeit",
        "stats.mode" => "Modus:",
        "stats.personal_time" => "Freizeitzeit:",
        "stats.learning_time" => "Lernzeit:",
        "tg.cmd.mode" => "Modus anzeigen oder wechseln: /mode [learning|personal]",
        "tg.mode.current" => "Aktueller Modus:",
        "tg.mode.usage" => "Verwendung: /mode oder /mode learning|personal",
        "tg.mode.switched" => "Modus gewechselt zu: {}",
        "tg.mode.already" => "Modus ist bereits: {}",
        "tg.notify.mode_personal" => "Modus auf Freizeit gewechselt",
        "tg.status.mode" => "Modus:",
        "tg.status.learning_today" => "Heute gelernt:",
        "tg.today.mode" => "Modus:",
        "tg.today.learning" => "Heute gelernt:",
        "tg.history.by_mode" => "Zeit nach Modus:",
        "tg.history.personal" => "Freizeit:",
        "tg.history.learning" => "Lernen:",
        "tg.btn.learning" => "📚 Lernen",
        "tg.btn.personal" => "🎮 Freizeit",

        // Fallback to English
        _ => ru(key),
    }
}

// ============================================================================
// Russian strings
// ============================================================================

fn ru(key: &str) -> &'static str {
    match key {
        // ----- Window Titles -----
        "window.settings" => "Настройки экранного времени",
        "window.passcode" => "Введите код доступа",
        "window.stats" => "Статистика за сегодня",
        "window.blocking" => "Экранное время — время вышло!",
        "window.about" => "О программе",

        // ----- Settings Dialog - Section Titles -----
        "settings.daily_limits" => "Ежедневные лимиты времени (минуты)",
        "settings.warning1" => "Первое предупреждение",
        "settings.warning2" => "Второе предупреждение",
        "settings.blocking_message" => "Сообщение при блокировке экрана",
        "settings.passcode" => "Изменить код доступа (оставьте пустым, чтобы сохранить)",
        "settings.telegram" => "Telegram Bot",
        "settings.lock_screen" => "Блокировка экрана",
        "settings.idle" => "Обнаружение бездействия",
        "settings.language" => "Язык",

        // ----- Settings Dialog - Labels -----
        "settings.minutes_before" => "Минут до:",
        "settings.message" => "Сообщение:",
        "settings.current" => "Текущий:",
        "settings.new" => "Новый:",
        "settings.confirm" => "Подтвердить:",
        "settings.enable_telegram" => "Включить Telegram Bot",
        "settings.bot_token" => "Токен бота:",
        "settings.chat_id" => "ID чата:",
        "settings.setup_wizard" => "Мастер настройки...",
        "settings.shutdown_timeout" => "Время до выключения:",
        "settings.auto_pause_idle" => "Авто-пауза при бездействии",
        "settings.idle_timeout" => "Время бездействия (мин):",

        // ----- Settings Dialog - Buttons -----
        "button.save" => "Сохранить",
        "button.cancel" => "Отмена",
        "button.ok" => "ОК",
        "button.close" => "Закрыть",
        "button.reset_timer" => "Сбросить время",

        // ----- Settings Dialog - Messages -----
        "settings.error.current_incorrect" => "Текущий код доступа неверен!",
        "settings.error.passcode_length" => "Новый код доступа должен содержать ровно 4 цифры!",
        "settings.error.passcode_mismatch" => "Новый код доступа и подтверждение не совпадают!",
        "settings.success.saved" => "Настройки успешно сохранены!",
        "settings.error" => "Ошибка",
        "settings.success" => "Настройки",

        // ----- Passcode Dialog -----
        "passcode.subtitle" => "Введите 4-значный код для продолжения",
        "passcode.incorrect" => "Неверный код",

        // ----- Stats Dialog -----
        "stats.title" => "Статистика за сегодня",
        "stats.day" => "День:",
        "stats.daily_limit" => "Дневной лимит:",
        "stats.time_used" => "Использованное время:",
        "stats.time_remaining" => "Оставшееся время:",
        "stats.pause_mode" => "Режим паузы",
        "stats.pause_used" => "Использованная пауза:",
        "stats.pause_remaining" => "Оставшаяся пауза:",
        "stats.pauses_today" => "Пауз за сегодня:",
        "stats.log" => "Журнал событий:",
        "stats.pause_disabled" => "Обратите внимание: функция паузы отключена",
        "stats.timer_reset" => "Таймер был сброшен до дневного лимита.",
        "stats.timer_reset_title" => "Таймер сброшен",

        // ----- Tray Menu -----
        "tray.tooltip" => "Screen Time Manager",
        "tray.stats" => "Статистика за сегодня...",
        "tray.settings" => "Настройки...",
        "tray.extend_15" => "Продлить на 15 мин",
        "tray.extend_45" => "Продлить на 45 мин",
        "tray.resume" => "Возобновить таймер",
        "tray.pause_idle" => "Пауза (Бездействие)",
        "tray.pause_disabled" => "Пауза (Отключена)",
        "tray.pause_budget_used" => "Пауза (Бюджет исчерпан)",
        "tray.pause_time_low" => "Пауза (Время слишком мало)",
        "tray.idle_paused" => "Бездействие: Приостановлено",
        "tray.show_warning" => "Показать предупреждение (5 с)",
        "tray.show_blocking" => "Показать экран блокировки",
        "tray.about" => "О программе",
        "tray.quit" => "Выйти",

        // ----- Blocking Screen -----
        "blocking.times_up" => "Время вышло!",
        "blocking.limit_reached" => "Достигнут лимит экранного времени",
        "blocking.extend_label" => "Продлить время (требуется код доступа):",
        "blocking.passcode_label" => "Введите код доступа для разблокировки:",
        "blocking.incorrect" => "Неверный код доступа!",
        "blocking.shutdown_in" => "Выключение через:",
        "blocking.shutdown_now" => "ВЫКЛЮЧЕНИЕ ЧЕРЕЗ:",
        "blocking.time_exceeded" => "Лимит времени превышен",
        "blocking.extend_15" => "+15 минут",
        "blocking.extend_30" => "+30 минут",
        "blocking.extend_60" => "+60 минут",
        "blocking.unlock" => "Разблокировать",
        "blocking.shutdown" => "Выключить",
        "blocking.confirm_shutdown" => "Вы уверены, что хотите выключить компьютер?",
        "blocking.confirm_title" => "Подтверждение выключения",
        "blocking.screen_locked" => "Экран заблокирован",

        // ----- About Dialog -----
        "about.text" => "Screen Time Manager v1.0.40\n\nПриложение для родительского контроля, позволяющее управлять временем, проводимым за экраном.\n\n(c) Simon Pamies",

        // ----- Pause Reasons -----
        "pause.disabled" => "Пауза отключена",
        "pause.budget_exhausted" => "Дневной лимит пауз исчерпан",
        "pause.cooldown" => "Действует перерыв между паузами",
        "pause.min_active" => "Требуется больше активного времени",
        "pause.time_too_low" => "Время слишком мало для паузы",

        // ----- Telegram Bot - Command Descriptions -----
        "tg.cmd.start" => "Запустить бота",
        "tg.cmd.status" => "Показать оставшееся время и статус",
        "tg.cmd.time" => "Быстрая проверка времени",
        "tg.cmd.extend" => "Увеличить время на минуты (например, /extend 30)",
        "tg.cmd.reduce" => "Уменьшить время на минуты (например, /reduce 30)",
        "tg.cmd.pause" => "Приостановить таймер",
        "tg.cmd.resume" => "Возобновить таймер",
        "tg.cmd.history" => "Показать активность пауз за сегодня",
        "tg.cmd.msg" => "Показать сообщение на экране (например, /msg Сделай домашнее задание!)",
        "tg.cmd.lock" => "Заблокировать экран",
        "tg.cmd.stop" => "Заблокировать экран (алиас)",
        "tg.cmd.reset" => "Сбросить таймер до дневного лимита",
        "tg.cmd.e30" => "Увеличить на 30 минут",
        "tg.cmd.e60" => "Увеличить на 60 минут",
        "tg.cmd.e120" => "Увеличить на 120 минут",
        "tg.cmd.chatid" => "Получить ID чата для настройки",
        "tg.cmd.help" => "Показать это сообщение помощи",

        // ----- Telegram Bot - Responses -----
        "tg.status.header" => "Статус экранного времени",
        "tg.status.remaining" => "Оставшееся время:",
        "tg.status.paused" => "Приостановлен:",
        "tg.status.pause_budget" => "Лимит пауз:",
        "tg.status.yes" => "Да",
        "tg.status.no" => "Нет",
        "tg.status.idle" => "Да (бездействие)",

        "tg.extend.specify_positive" => "Пожалуйста, укажите положительное количество минут",
        "tg.extend.max_120" => "Максимальное увеличение — 120 минут",
        "tg.extend.success" => "Увеличено на {} мин\nОставшееся время: ",
        "tg.extend.success_learning" => "✅ Потолок обучения увеличен на {} мин",
        "tg.extend.success_personal" => "✅ Личное время увеличено на {} мин\nОставшееся время: ",
        "tg.extend.new_learning_limit" => "Новый потолок обучения на сегодня:",
        "tg.extend.learning_remaining" => "Учёбы осталось на сегодня:",
        "tg.extend.no_cap" => "Без лимита",
        "tg.extend.lock_lifted" => "Потолок обучения был достигнут — блокировка снята.",

        "tg.reduce.specify_positive" => "Пожалуйста, укажите положительное количество минут",
        "tg.reduce.max_120" => "Максимальное уменьшение — 120 минут",
        "tg.reduce.not_enough" => "Невозможно уменьшить — недостаточно времени",
        "tg.reduce.success" => "Уменьшено на {} мин\nОставшееся время: ",
        "tg.reduce.success_learning" => "⏬ Бонус обучения уменьшен на {} мин",
        "tg.reduce.success_personal" => "⏬ Личное время уменьшено на {} мин\nОставшееся время: ",
        "tg.reduce.bonus_left" => "Бонус обучения остался:",
        "tg.reduce.new_learning_limit" => "Новый потолок обучения на сегодня:",
        "tg.reduce.no_learning_bonus" => "Невозможно уменьшить — бонуса обучения на сегодня нет",

        "tg.pause.already_paused" => "Таймер уже приостановлен. Используйте /resume для продолжения.",
        "tg.pause.idle_paused" => "Таймер уже приостановлен (из-за бездействия). Он автоматически возобновится при обнаружении ввода.",
        "tg.pause.success" => "Таймер приостановлен",
        "tg.pause.failed" => "Таймер не был приостановлен (неожидаемое состояние)",
        "tg.pause.cannot" => "Невозможно приостановить:",

        "tg.resume.idle_auto" => "Таймер на паузе из-за бездействия. Он автоматически возобновится при обнаружении ввода.",
        "tg.resume.not_paused" => "Таймер не приостановлен",
        "tg.resume.success" => "Таймер возобновлен",
        "tg.resume.failed" => "Таймер все еще приостановлен (неожидаемое состояние)",
        "tg.resume.cannot" => "Невозможно возобновить:",

        "tg.history.header" => "Активность за сегодня",
        "tg.history.uptime" => "Время работы:",
        "tg.history.pause_used" => "Пауза использована:",
        "tg.history.no_events" => "Сегодня не было событий пауз",

        "tg.msg.provide" => "Пожалуйста, укажите сообщение, например: /msg Сделай домашнее задание!",
        "tg.msg.shown" => "Сообщение показано:",

        "tg.reset.success" => "Сброс таймера до дневного лимита",
        "tg.reset.remaining" => "Оставшееся время:",

        "tg.lock.success" => "Экран заблокирован",

        "tg.error.unknown_cmd" => "Неизвестная команда. Используйте /help для просмотра доступных команд.",
        "tg.error.unauthorized" => "Доступ запрещён. Этот бот настроен для конкретного пользователя.",
        "tg.error.no_admin" => "Админ не настроен. Пожалуйста, установите ваш chat ID в настройках.",
        "tg.chatid.your_id" => "Ваш ID чата:",

        "tg.notify.started" => "Screen Time Manager запущен",
        "tg.notify.shutdown" => "Screen Time Manager завершает работу",

        // ----- Telegram Setup Wizard -----
        "wizard.title" => "Мастер настройки Telegram",
        "wizard.step" => "Шаг",
        "wizard.of" => "из",
        "wizard.next" => "Вперед",
        "wizard.back" => "Назад",
        "wizard.finish" => "Завершить",
        "wizard.cancel" => "Отмена",
        "wizard.skip" => "Пропустить",

        // Step 1: Welcome
        "wizard.welcome.title" => "Удаленный контроль через Telegram",
        "wizard.welcome.desc1" => "Контроль Screen Time Manager с вашего телефона!",
        "wizard.welcome.desc2" => "С помощью Telegram вы можете:",
        "wizard.welcome.feature1" => "Проверять оставшееся время",
        "wizard.welcome.feature2" => "Удаленно увеличивать или уменьшать время",
        "wizard.welcome.feature3" => "Мгновенная блокировка экрана",
        "wizard.welcome.feature4" => "Получение уведомлений",
        "wizard.welcome.ready" => "Давайте настроим его в 3 простых шагах!",

        // Step 2: Create Bot
        "wizard.bot.title" => "Создайте своего бота",
        "wizard.bot.step1" => "1. Откройте Telegram на своем телефоне или ПК",
        "wizard.bot.step2" => "2. Найдите  @BotFather",
        "wizard.bot.step3" => "3. Отправьте сообщение:  /newbot",
        "wizard.bot.step4" => "4. Выберите имя (напр., \"Дневной лимит ребенка\")",
        "wizard.bot.step5" => "5. Придумайте имя на латинице, заканчивающееся на 'bot'",
        "wizard.bot.step6" => "6. BotFather выдаст вам токен - скопируйте его!",
        "wizard.bot.hint" => "Токен выглядит так: 123456789:ABCdef...",

        // Step 3: Enter Token
        "wizard.token.title" => "Введите токен вашего бота",
        "wizard.token.label" => "Вставьте токен из BotFather:",
        "wizard.token.placeholder" => "123456789:ABCdefGHI...",
        "wizard.token.invalid" => "Это не похоже на действительный токен",
        "wizard.token.valid" => "Токен выглядит правильно!",

        // Step 4: Connect
        "wizard.connect.title" => "Подключитесь к вашему боту",
        "wizard.connect.step1" => "1. Откройте Telegram",
        "wizard.connect.step2" => "2. Найдите вашего нового бота",
        "wizard.connect.step3" => "3. Нажмите START или отправьте любое сообщение",
        "wizard.connect.waiting" => "Ожидание вашего сообщения...",
        "wizard.connect.detected" => "Подключение обнаружено!",
        "wizard.connect.chatid" => "Ваш ID чата:",

        // Step 5: Success
        "wizard.success.title" => "Настройка завершена!",
        "wizard.success.desc" => "Ваш Telegram-бот готов к использованию.",
        "wizard.success.test" => "Тестовое сообщение было отправлено на ваш телефон.",
        "wizard.success.commands" => "Попробуйте эти команды в Telegram:",
        "wizard.success.cmd1" => "/status - Проверить оставшееся время",
        "wizard.success.cmd2" => "/extend 30 - Добавить 30 минут",
        "wizard.success.cmd3" => "/lock - Заблокировать экран",
        "wizard.success.cmd4" => "/help - Посмотреть все команды",

        // ----- Offline codes, lesson mode, Telegram buttons (new) -----
        "settings.all_days_monday" => "Все дни как в Пн",
        "settings.offline_codes" => "Офлайн-коды...",
        "offline.title" => "Офлайн-коды",
        "offline.info" => "Нет интернета или Telegram? Добавьте этот ключ в приложение-аутентификатор (Google Authenticator, Aegis, 2FAS и др.) как ключ на основе времени: 6 цифр, 30 с, SHA-1:\n\n{}\n\nНа экране блокировки ребёнок вводит текущий 6-значный код вместо кода доступа. Каждый код действует только один раз.\n\nСоздать новый ключ? Старый перестанет работать.",
        "offline.new_key" => "Новый ключ:\n\n{}\n\nДобавьте его в приложение-аутентификатор и удалите старую запись.",
        "offline.error" => "Не удалось создать секретный ключ.",
        "tg.today.header" => "Сегодня",
        "tg.today.limit" => "Лимит на сегодня:",
        "tg.today.used" => "Использовано:",
        "tg.today.lesson" => "До конца режима урока:",
        "tg.wl.usage" => "Использование: /whitelist 60 (минуты, максимум 240) или /whitelist off",
        "tg.wl.started" => "Режим урока включён на {} мин. Таймер остановлен.",
        "tg.wl.cancelled" => "Режим урока завершён. Таймер снова идёт.",
        "tg.wl.not_active" => "Режим урока не включён.",
        "tg.wl.max" => "Максимум — 240 минут.",
        "tg.menu.title" => "Выберите действие:",
        "tg.btn.today" => "📊 Сегодня",
        "tg.btn.lock" => "🔒 Заблокировать",
        "tg.btn.pause" => "⏸ Пауза",
        "tg.btn.resume" => "▶️ Продолжить",
        "tg.btn.lesson60" => "📚 Урок 60 мин",
        "tg.btn.lesson120" => "📚 Урок 120 мин",
        "tg.btn.lesson_off" => "⛔ Завершить урок",

        // ----- Learning / Personal modes -----
        "overlay.learning" => "Учёба",
        "mode.learning" => "Учёба",
        "mode.personal" => "Личное время",
        "banner.learning_mode" => "Включён режим учёбы. Переключитесь на личное время для развлечений.",
        "banner.personal_button" => "Личное время",
        "tray.mode_learning" => "Режим: Учёба",
        "tray.mode_personal" => "Режим: Личное время",
        "settings.learning" => "Режим учёбы",
        "settings.learning_limit" => "Дневной лимит учёбы (мин, 0 = без лимита):",
        "settings.notify_mode_switch" => "Уведомлять при переключении на личное время",
        "stats.mode" => "Режим:",
        "stats.personal_time" => "Личное время:",
        "stats.learning_time" => "Время учёбы:",
        "tg.cmd.mode" => "Показать или сменить режим: /mode [learning|personal]",
        "tg.mode.current" => "Текущий режим:",
        "tg.mode.usage" => "Использование: /mode или /mode learning|personal",
        "tg.mode.switched" => "Режим переключён на: {}",
        "tg.mode.already" => "Режим уже: {}",
        "tg.notify.mode_personal" => "Режим переключён на личное время",
        "tg.status.mode" => "Режим:",
        "tg.status.learning_today" => "Учёба сегодня:",
        "tg.today.mode" => "Режим:",
        "tg.today.learning" => "Учёба сегодня:",
        "tg.history.by_mode" => "Время по режимам:",
        "tg.history.personal" => "Личное время:",
        "tg.history.learning" => "Учёба:",
        "tg.btn.learning" => "📚 Учёба",
        "tg.btn.personal" => "🎮 Личное",

        // Fallback - return empty string for unknown keys (should not happen in practice)
        _ => "",
    }
}