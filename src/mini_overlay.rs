//! Mini overlay module
//! Small, always-visible display showing remaining time

use std::mem::zeroed;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicI64, AtomicPtr, Ordering};
use std::sync::Mutex;
use windows::{
    core::w,
    Win32::{
        Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
        Graphics::Gdi::{
            BeginPaint, CreateFontW, CreateSolidBrush, DeleteObject, EndPaint, FillRect,
            InvalidateRect, PtInRect, SelectObject, SetBkMode, SetTextColor, DrawTextW,
            DT_RIGHT, DT_SINGLELINE, DT_VCENTER, FW_NORMAL, PAINTSTRUCT, TRANSPARENT,
        },
        System::SystemInformation::GetTickCount,
        UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
        UI::WindowsAndMessaging::*,
    },
};

use crate::blocking::REMAINING_SECONDS;
use crate::constants::*;
use crate::database;
use crate::dpi::scale;
use crate::i18n;
use crate::mode::Mode;
use crate::tick::{tick, CountedMode, TickInput};

/// Global state for mini overlay window
pub static MINI_OVERLAY_HWND: AtomicPtr<std::ffi::c_void> = AtomicPtr::new(std::ptr::null_mut());
pub static MINI_OVERLAY_VISIBLE: AtomicBool = AtomicBool::new(false);

/// Last local date seen by the tick timer (for midnight rollover)
static LAST_DATE: Mutex<Option<String>> = Mutex::new(None);

// Pause state tracking
pub static IS_PAUSED: AtomicBool = AtomicBool::new(false);
pub static PAUSE_START_TIMESTAMP: AtomicI64 = AtomicI64::new(0);
pub static CURRENT_PAUSE_DURATION: AtomicI32 = AtomicI32::new(0);
pub static SESSION_ACTIVE_SECONDS: AtomicI32 = AtomicI32::new(0);
/// Accumulated learning time today (seconds).
pub static LEARNING_SECONDS_TODAY: AtomicI32 = AtomicI32::new(0);

// Idle detection state (independent from manual pause)
pub static IS_IDLE_PAUSED: AtomicBool = AtomicBool::new(false);

/// True while the mouse pointer is over the overlay (it then gets a solid background)
pub static MINI_HOVER: AtomicBool = AtomicBool::new(false);

/// Timer ID for updating the mini overlay
pub const TIMER_MINI_UPDATE: usize = 10;
/// Timer ID for hover detection (the window is click-through, so it gets no mouse messages)
pub const TIMER_MINI_HOVER: usize = 11;

/// Mini overlay base dimensions (at 96 DPI / 100% scaling)
const MINI_WIDTH_BASE: i32 = 188;
const MINI_HEIGHT_BASE: i32 = 38;
/// Gap to the right edge of the work area
const MINI_MARGIN_RIGHT_BASE: i32 = 20;
/// Distance from the bottom of the work area (= top of the taskbar). Chosen so the timer
/// sits just above the "Activate Windows" watermark, if there is one. Tweak to taste.
const MINI_ABOVE_BOTTOM_BASE: i32 = 110;

/// Background colour that is made fully transparent in the normal (non-hover) state.
/// Must differ from every colour used for text.
const COLOR_KEY: u32 = 0x00010101;
/// Text opacity in the normal state (0-255) and window opacity while hovered
const ALPHA_IDLE: u8 = 175;
const ALPHA_HOVER: u8 = 200;

/// Work area of the primary monitor (screen minus taskbar)
unsafe fn work_area() -> RECT {
    let mut r: RECT = zeroed();
    let ok = SystemParametersInfoW(
        SPI_GETWORKAREA,
        0,
        Some(&mut r as *mut RECT as *mut std::ffi::c_void),
        SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
    )
    .is_ok();
    if !ok {
        r = RECT {
            left: 0,
            top: 0,
            right: GetSystemMetrics(SM_CXSCREEN),
            bottom: GetSystemMetrics(SM_CYSCREEN),
        };
    }
    r
}

/// Normal state: only the text is visible (background keyed out), like the
/// Windows activation watermark. Hover: the solid, slightly see-through box.
unsafe fn apply_visual_mode(hwnd: HWND, hovered: bool) {
    if hovered {
        let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), ALPHA_HOVER, LWA_ALPHA);
    } else {
        let _ = SetLayeredWindowAttributes(
            hwnd,
            COLORREF(COLOR_KEY),
            ALPHA_IDLE,
            LWA_COLORKEY | LWA_ALPHA,
        );
    }
}

/// Create the mini overlay window
pub unsafe fn create_mini_overlay(hinstance: windows::Win32::Foundation::HMODULE) {
    let class_name = w!("ScreenTimeMiniOverlayClass");

    // Apply DPI scaling to dimensions
    let mini_width = scale(MINI_WIDTH_BASE);
    let mini_height = scale(MINI_HEIGHT_BASE);
    let work = work_area();

    // Bottom-right corner of the work area, slightly above the activation watermark
    let x = work.right - mini_width - scale(MINI_MARGIN_RIGHT_BASE);
    let y = work.bottom - scale(MINI_ABOVE_BOTTOM_BASE) - mini_height;

    let ex_style = WS_EX_TOPMOST | WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT;

    let hwnd = CreateWindowExW(
        ex_style,
        class_name,
        w!("Screen Time"),
        WS_POPUP,
        x,
        y,
        mini_width,
        mini_height,
        None,
        None,
        hinstance,
        None,
    )
    .expect("Failed to create mini overlay window");

    // Text-only look until the pointer hovers over it
    apply_visual_mode(hwnd, false);

    MINI_OVERLAY_HWND.store(hwnd.0, Ordering::SeqCst);
}

/// Show the mini overlay and start the update timer
pub unsafe fn show_mini_overlay() {
    let hwnd = HWND(MINI_OVERLAY_HWND.load(Ordering::SeqCst));
    if hwnd.0.is_null() {
        return;
    }

    MINI_OVERLAY_VISIBLE.store(true, Ordering::SeqCst);

    let _ = InvalidateRect(hwnd, None, true);
    let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);

    // Update every second
    let _ = SetTimer(hwnd, TIMER_MINI_UPDATE, 1000, None);
    // Hover detection
    let _ = SetTimer(hwnd, TIMER_MINI_HOVER, 100, None);
}

/// Hide the mini overlay
pub unsafe fn hide_mini_overlay() {
    let hwnd = HWND(MINI_OVERLAY_HWND.load(Ordering::SeqCst));
    if hwnd.0.is_null() {
        return;
    }

    MINI_OVERLAY_VISIBLE.store(false, Ordering::SeqCst);

    let _ = KillTimer(hwnd, TIMER_MINI_UPDATE);
    let _ = KillTimer(hwnd, TIMER_MINI_HOVER);
    if MINI_HOVER.swap(false, Ordering::SeqCst) {
        apply_visual_mode(hwnd, false);
    }
    let _ = ShowWindow(hwnd, SW_HIDE);
}

/// Update the mini overlay display
pub unsafe fn update_mini_overlay() {
    let hwnd = HWND(MINI_OVERLAY_HWND.load(Ordering::SeqCst));
    if hwnd.0.is_null() {
        return;
    }

    let _ = InvalidateRect(hwnd, None, true);
}

/// Format seconds into a compact string (e.g., "1:30:45" or "30:45")
fn format_time_compact(seconds: i32) -> String {
    if seconds < 0 {
        return String::from("--:--");
    }

    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let secs = seconds % 60;

    if hours > 0 {
        format!("{}:{:02}:{:02}", hours, minutes, secs)
    } else {
        format!("{}:{:02}", minutes, secs)
    }
}

/// Format accumulated learning time as H:MM:SS
fn format_time_learning(seconds: i32) -> String {
    if seconds < 0 {
        return String::from("--:--:--");
    }
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let secs = seconds % 60;
    format!("{}:{:02}:{:02}", hours, minutes, secs)
}

/// Get color based on remaining time
fn get_time_color(seconds: i32) -> u32 {
    if seconds < 0 {
        COLOR_TEXT_LIGHT
    } else if seconds <= 60 {
        // Red when less than 1 minute
        0x004444FF
    } else if seconds <= 300 {
        // Orange when less than 5 minutes
        COLOR_ACCENT
    } else {
        // Soft light grey otherwise (stays unobtrusive, like a watermark)
        0x00E6E6E6
    }
}

// ============================================================================
// Pause Mode Functions
// ============================================================================

/// Check if timer is currently paused
pub fn is_paused() -> bool {
    IS_PAUSED.load(Ordering::SeqCst)
}

/// Reason why pause is not available
#[derive(Debug, Clone)]
pub enum PauseBlockedReason {
    Disabled,
    BudgetExhausted,
    CooldownActive { seconds_remaining: i32 },
    MinActiveTimeNotMet { seconds_remaining: i32 },
    TimeTooLow,
}

/// Check if pause is currently available and return reason if not
pub fn can_pause() -> Result<(), PauseBlockedReason> {
    // Already paused - can always unpause
    if IS_PAUSED.load(Ordering::SeqCst) {
        return Ok(());
    }

    // Check if pause feature is enabled
    if !database::is_pause_enabled() {
        return Err(PauseBlockedReason::Disabled);
    }

    let config = database::get_pause_config();

    // Check if remaining time is too low (< 1 minute)
    let remaining = REMAINING_SECONDS.load(Ordering::SeqCst);
    if remaining < 60 {
        return Err(PauseBlockedReason::TimeTooLow);
    }

    // Check daily budget
    let pause_used = database::get_pause_used_today();
    let budget_seconds = (config.daily_budget_minutes * 60) as i32;
    if pause_used >= budget_seconds {
        return Err(PauseBlockedReason::BudgetExhausted);
    }

    // Check cooldown
    let last_pause_end = database::get_last_pause_end();
    let current_time = database::get_current_timestamp();
    let cooldown_seconds = (config.cooldown_minutes * 60) as i64;
    let time_since_last_pause = current_time - last_pause_end;

    if last_pause_end > 0 && time_since_last_pause < cooldown_seconds {
        let remaining_cooldown = (cooldown_seconds - time_since_last_pause) as i32;
        return Err(PauseBlockedReason::CooldownActive {
            seconds_remaining: remaining_cooldown,
        });
    }

    // Check minimum active time
    let session_active = SESSION_ACTIVE_SECONDS.load(Ordering::SeqCst);
    let min_active_seconds = (config.min_active_time_minutes * 60) as i32;

    if session_active < min_active_seconds {
        let remaining_active = min_active_seconds - session_active;
        return Err(PauseBlockedReason::MinActiveTimeNotMet {
            seconds_remaining: remaining_active,
        });
    }

    Ok(())
}

/// Get remaining pause budget in seconds
pub fn get_remaining_pause_budget() -> i32 {
    let config = database::get_pause_config();
    let budget_seconds = (config.daily_budget_minutes * 60) as i32;
    let used = database::get_pause_used_today();
    (budget_seconds - used).max(0)
}

/// Get maximum pause duration for current pause (considering budget and config)
pub fn get_max_pause_duration() -> i32 {
    let config = database::get_pause_config();
    let max_single = (config.max_duration_minutes * 60) as i32;
    let remaining_budget = get_remaining_pause_budget();
    max_single.min(remaining_budget)
}

/// Toggle pause state - returns true if now paused, false if resumed
pub fn toggle_pause() -> Result<bool, PauseBlockedReason> {
    if IS_PAUSED.load(Ordering::SeqCst) {
        // Currently paused - resume
        resume_timer();
        Ok(false)
    } else {
        // Not paused - try to pause
        can_pause()?;
        pause_timer();
        Ok(true)
    }
}

/// Pause the timer
fn pause_timer() {
    let timestamp = database::get_current_timestamp();
    PAUSE_START_TIMESTAMP.store(timestamp, Ordering::SeqCst);
    CURRENT_PAUSE_DURATION.store(0, Ordering::SeqCst);
    IS_PAUSED.store(true, Ordering::SeqCst);

    // Update display immediately
    unsafe {
        let hwnd = HWND(MINI_OVERLAY_HWND.load(Ordering::SeqCst));
        if !hwnd.0.is_null() {
            let _ = InvalidateRect(hwnd, None, true);
        }
    }
}

/// Persist the end of a pause of `pause_duration` seconds.
fn record_pause_end(pause_duration: i32) {
    // Update total pause used today
    let total_used = database::get_pause_used_today() + pause_duration;
    database::save_pause_used_today(total_used);

    // Log the pause event
    database::log_pause_event(pause_duration);

    // Save last pause end timestamp
    let timestamp = database::get_current_timestamp();
    database::save_last_pause_end(timestamp);
}

/// Resume the timer (end pause)
fn resume_timer() {
    let pause_duration = CURRENT_PAUSE_DURATION.load(Ordering::SeqCst);
    record_pause_end(pause_duration);

    // Reset pause state
    IS_PAUSED.store(false, Ordering::SeqCst);
    PAUSE_START_TIMESTAMP.store(0, Ordering::SeqCst);
    CURRENT_PAUSE_DURATION.store(0, Ordering::SeqCst);

    // Update display immediately
    unsafe {
        let hwnd = HWND(MINI_OVERLAY_HWND.load(Ordering::SeqCst));
        if !hwnd.0.is_null() {
            let _ = InvalidateRect(hwnd, None, true);
        }
    }
}



// ============================================================================
// Idle Detection Functions
// ============================================================================

/// Get the number of seconds since the last user input (mouse/keyboard)
fn get_idle_seconds() -> u32 {
    unsafe {
        let mut lii: LASTINPUTINFO = zeroed();
        lii.cbSize = std::mem::size_of::<LASTINPUTINFO>() as u32;
        if GetLastInputInfo(&mut lii).as_bool() {
            let now = GetTickCount();
            now.wrapping_sub(lii.dwTime) / 1000
        } else {
            0
        }
    }
}

/// Check if timer is currently idle-paused
pub fn is_idle_paused() -> bool {
    IS_IDLE_PAUSED.load(Ordering::SeqCst)
}

/// Window procedure for the mini overlay
pub unsafe extern "system" fn mini_overlay_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);

            let mut rect: RECT = zeroed();
            GetClientRect(hwnd, &mut rect).ok();

            let paused = IS_PAUSED.load(Ordering::SeqCst);
            let idle_paused = IS_IDLE_PAUSED.load(Ordering::SeqCst);
            let hovered = MINI_HOVER.load(Ordering::SeqCst);

            // Normal state: paint the key colour (-> fully transparent, only the text
            // remains). Hover: the solid box, whose colour changes when paused.
            let bg_color = if !hovered {
                COLOR_KEY
            } else if paused {
                0x00332200 // Brownish when manually paused
            } else if idle_paused {
                0x00333333 // Grey when idle-paused
            } else {
                0x00222222 // Normal
            };
            let bg_brush = CreateSolidBrush(COLORREF(bg_color));
            FillRect(hdc, &rect, bg_brush);
            let _ = DeleteObject(bg_brush);

            // Get remaining time and pause info
            let remaining = REMAINING_SECONDS.load(Ordering::SeqCst);
            let learning = LEARNING_SECONDS_TODAY.load(Ordering::SeqCst);
            let current_mode = crate::mode::current();

            let whitelist_left = crate::whitelist::remaining_seconds();

            let mode_text = || match current_mode {
                Mode::Personal => format_time_compact(remaining),
                Mode::Learning => format!("{} {}", i18n::t("overlay.learning"), format_time_learning(learning)),
            };
            let mode_color = || match current_mode {
                Mode::Personal => get_time_color(remaining),
                Mode::Learning => {
                    let limit_seconds = crate::mode::effective_learning_limit_seconds();
                    if limit_seconds > 0 {
                        get_time_color(limit_seconds - learning)
                    } else {
                        0x00E6E6E6
                    }
                }
            };

            let (display_text, color) = if whitelist_left > 0 {
                // Lesson mode: the limit is lifted, show how long that lasts
                (format!("\u{221E} {}", format_time_compact(whitelist_left)), 0x0088DD88_u32)
            } else if paused {
                // Show pause indicator and remaining pause time
                let pause_duration = CURRENT_PAUSE_DURATION.load(Ordering::SeqCst);
                let max_duration = get_max_pause_duration();
                let pause_remaining = max_duration - pause_duration;

                // Format: "II 0:45" (pause symbol + remaining pause time)
                let pause_time_str = format_time_compact(pause_remaining);
                (format!("II {}", pause_time_str), 0x0066CCFF_u32) // Cyan/light blue for paused
            } else if idle_paused {
                // Show idle indicator with the active mode's time
                (format!("ZZ {}", mode_text()), 0x00888888_u32) // Grey/muted for idle
            } else {
                // Normal display: remaining time in Personal, learning time in Learning
                let text = mode_text();
                (text, mode_color())
            };

            // Draw time. ClearType needs an opaque background; on the keyed-out
            // background plain anti-aliasing (4) avoids coloured fringes.
            let quality: u32 = if hovered { 5 } else { 4 };
            let hfont = CreateFontW(
                scale(25), 0, 0, 0,
                FW_NORMAL.0 as i32,
                0, 0, 0, 0, 0, 0, quality, 0,
                w!("Segoe UI"),
            );

            let old_font = SelectObject(hdc, hfont);
            SetBkMode(hdc, TRANSPARENT);

            let mut wide_text: Vec<u16> = display_text.encode_utf16().collect();
            // Right-aligned with a small inner padding
            rect.right -= scale(8);

            if !hovered {
                // Thin dark shadow keeps the text readable on light wallpapers
                let mut shadow_rect = RECT {
                    left: rect.left + 1,
                    top: rect.top + 1,
                    right: rect.right + 1,
                    bottom: rect.bottom + 1,
                };
                SetTextColor(hdc, COLORREF(0x00303030));
                DrawTextW(hdc, &mut wide_text, &mut shadow_rect, DT_RIGHT | DT_VCENTER | DT_SINGLELINE);
            }

            SetTextColor(hdc, COLORREF(color));
            DrawTextW(hdc, &mut wide_text, &mut rect, DT_RIGHT | DT_VCENTER | DT_SINGLELINE);

            SelectObject(hdc, old_font);
            let _ = DeleteObject(hfont);

            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_ERASEBKGND => {
            // WM_PAINT paints the whole client area itself; erasing with the class
            // brush first would make the transparent state flicker.
            LRESULT(1)
        }
        WM_TIMER => {
            if wparam.0 == TIMER_MINI_HOVER {
                let mut pt: POINT = zeroed();
                let mut win_rect: RECT = zeroed();
                let inside = GetCursorPos(&mut pt).is_ok()
                    && GetWindowRect(hwnd, &mut win_rect).is_ok()
                    && PtInRect(&win_rect, pt).as_bool();
                if inside != MINI_HOVER.swap(inside, Ordering::SeqCst) {
                    apply_visual_mode(hwnd, inside);
                    let _ = InvalidateRect(hwnd, None, true);
                }
                return LRESULT(0);
            }
            if wparam.0 == TIMER_MINI_UPDATE {
                // Midnight rollover: reload today's date-keyed counters.
                let today = database::get_today_date();
                let day_changed = {
                    let mut guard = LAST_DATE.lock().unwrap();
                    match guard.as_deref() {
                        None => {
                            *guard = Some(today);
                            false
                        }
                        Some(prev) if prev != today => {
                            *guard = Some(today);
                            true
                        }
                        _ => false,
                    }
                };
                if day_changed {
                    let weekday = database::get_current_weekday();
                    let daily_limit = (database::get_daily_limit(weekday) * 60) as i32;
                    let remaining = database::load_remaining_time().unwrap_or(daily_limit);
                    REMAINING_SECONDS.store(remaining, Ordering::SeqCst);
                    let learning = database::get_mode_time_today("learning");
                    LEARNING_SECONDS_TODAY.store(learning, Ordering::SeqCst);
                    let learning_bonus = database::get_learning_bonus_today();
                    crate::blocking::LEARNING_BONUS_SECONDS.store(learning_bonus, Ordering::SeqCst);
                    let session = database::get_session_active_time();
                    SESSION_ACTIVE_SECONDS.store(session, Ordering::SeqCst);
                }

                let whitelisted = crate::whitelist::is_active();
                if crate::whitelist::take_just_ended()
                    && crate::mode::is_limit_reached(crate::mode::current())
                {
                    // Lesson mode ran out while the active limit is exhausted: lock again
                    let msg = database::get_blocking_message();
                    crate::blocking::show_blocking_overlay(&msg);
                }

                let old_pause_duration = CURRENT_PAUSE_DURATION.load(Ordering::SeqCst);
                let (warn1_mins, _) = database::get_warning_config(1);
                let (warn2_mins, _) = database::get_warning_config(2);
                let pause_config = database::get_pause_config();

                let input = TickInput {
                    mode: crate::mode::current(),
                    whitelist_active: whitelisted,
                    manually_paused: IS_PAUSED.load(Ordering::SeqCst),
                    idle_paused: IS_IDLE_PAUSED.load(Ordering::SeqCst),
                    idle_enabled: database::is_idle_enabled(),
                    idle_seconds: get_idle_seconds(),
                    idle_timeout_seconds: database::get_idle_timeout_minutes() * 60,
                    media_playing: crate::media_activity::is_media_playing_cached(),
                    pause_duration_seconds: old_pause_duration,
                    max_pause_duration_seconds: (pause_config.max_duration_minutes * 60) as i32,
                    remaining_seconds: REMAINING_SECONDS.load(Ordering::SeqCst),
                    learning_seconds_today: LEARNING_SECONDS_TODAY.load(Ordering::SeqCst),
                    learning_limit_seconds: crate::mode::effective_learning_limit_seconds(),
                    session_active_seconds: SESSION_ACTIVE_SECONDS.load(Ordering::SeqCst),
                    warning1_seconds: (warn1_mins * 60) as i32,
                    warning2_seconds: (warn2_mins * 60) as i32,
                };
                let output = tick(&input);

                IS_PAUSED.store(output.manually_paused, Ordering::SeqCst);
                IS_IDLE_PAUSED.store(output.idle_paused, Ordering::SeqCst);
                CURRENT_PAUSE_DURATION.store(output.pause_duration_seconds, Ordering::SeqCst);
                REMAINING_SECONDS.store(output.remaining_seconds, Ordering::SeqCst);
                LEARNING_SECONDS_TODAY.store(output.learning_seconds_today, Ordering::SeqCst);
                SESSION_ACTIVE_SECONDS.store(output.session_active_seconds, Ordering::SeqCst);

                if output.auto_resumed {
                    record_pause_end(old_pause_duration + 1);
                    PAUSE_START_TIMESTAMP.store(0, Ordering::SeqCst);
                    CURRENT_PAUSE_DURATION.store(0, Ordering::SeqCst);
                }

                if let Some(counted) = output.counted_mode {
                    match counted {
                        CountedMode::Personal => {
                            database::add_mode_time_today("personal", 1);
                            if output.remaining_seconds % 30 == 0 {
                                database::save_remaining_time(output.remaining_seconds);
                            }
                        }
                        CountedMode::Learning => {
                            database::add_mode_time_today("learning", 1);
                        }
                    }
                    if output.session_active_seconds % 30 == 0 {
                        database::save_session_active_time(output.session_active_seconds);
                    }
                }

                if output.warning1_triggered {
                    let (_, msg) = database::get_warning_config(1);
                    crate::overlay::show_overlay(&msg, 10);
                }
                if output.warning2_triggered {
                    let (_, msg) = database::get_warning_config(2);
                    crate::overlay::show_overlay(&msg, 10);
                }
                if output.limit_just_reached {
                    let msg = database::get_blocking_message();
                    crate::blocking::show_blocking_overlay(&msg);
                }

                let _ = InvalidateRect(hwnd, None, true);
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

/// Register the mini overlay window class
pub unsafe fn register_mini_overlay_class(hinstance: windows::Win32::Foundation::HMODULE) {
    let class_name = w!("ScreenTimeMiniOverlayClass");
    let wnd_class = WNDCLASSW {
        style: CS_HREDRAW | CS_VREDRAW,
        lpfnWndProc: Some(mini_overlay_proc),
        hInstance: hinstance.into(),
        lpszClassName: class_name,
        hbrBackground: CreateSolidBrush(COLORREF(0x00222222)),
        ..zeroed()
    };

    if RegisterClassW(&wnd_class) == 0 {
        panic!("Failed to register mini overlay window class");
    }
}
