//! Mini overlay module
//! Small, always-visible display showing remaining time

use std::mem::zeroed;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicI64, AtomicPtr, Ordering};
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

/// Global state for mini overlay window
pub static MINI_OVERLAY_HWND: AtomicPtr<std::ffi::c_void> = AtomicPtr::new(std::ptr::null_mut());
pub static MINI_OVERLAY_VISIBLE: AtomicBool = AtomicBool::new(false);

// Pause state tracking
pub static IS_PAUSED: AtomicBool = AtomicBool::new(false);
pub static PAUSE_START_TIMESTAMP: AtomicI64 = AtomicI64::new(0);
pub static CURRENT_PAUSE_DURATION: AtomicI32 = AtomicI32::new(0);
pub static SESSION_ACTIVE_SECONDS: AtomicI32 = AtomicI32::new(0);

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

/// Resume the timer (end pause)
fn resume_timer() {
    let pause_duration = CURRENT_PAUSE_DURATION.load(Ordering::SeqCst);

    // Update total pause used today
    let total_used = database::get_pause_used_today() + pause_duration;
    database::save_pause_used_today(total_used);

    // Log the pause event
    database::log_pause_event(pause_duration);

    // Save last pause end timestamp
    let timestamp = database::get_current_timestamp();
    database::save_last_pause_end(timestamp);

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

/// Force resume (called when max duration reached)
fn force_resume() {
    resume_timer();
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

/// Check idle state and update IS_IDLE_PAUSED accordingly
fn check_idle_state() {
    // Skip if idle detection is disabled
    if !database::is_idle_enabled() {
        // If it was idle-paused but feature got disabled, resume
        if IS_IDLE_PAUSED.load(Ordering::SeqCst) {
            IS_IDLE_PAUSED.store(false, Ordering::SeqCst);
        }
        return;
    }

    let idle_seconds = get_idle_seconds();
    let threshold_seconds = database::get_idle_timeout_minutes() * 60;
    let currently_idle_paused = IS_IDLE_PAUSED.load(Ordering::SeqCst);

    // Playing media counts as activity and prevents the idle-based pause.
    let idle_seconds = if crate::media_activity::is_media_playing_cached() {
        0
    } else {
        idle_seconds
    };

    if idle_seconds >= threshold_seconds {
        // User is idle - pause if not already paused (manual or idle)
        if !currently_idle_paused && !IS_PAUSED.load(Ordering::SeqCst) {
            IS_IDLE_PAUSED.store(true, Ordering::SeqCst);
        }
    } else if currently_idle_paused {
        // User is back - resume from idle pause
        IS_IDLE_PAUSED.store(false, Ordering::SeqCst);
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

            let whitelist_left = crate::whitelist::remaining_seconds();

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
                // Show idle indicator with remaining time
                let time_str = format_time_compact(remaining);
                (format!("ZZ {}", time_str), 0x00888888_u32) // Grey/muted for idle
            } else {
                // Normal display
                let time_str = format_time_compact(remaining);
                let color = get_time_color(remaining);
                (time_str, color)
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
                let paused = IS_PAUSED.load(Ordering::SeqCst);
                let idle_paused = IS_IDLE_PAUSED.load(Ordering::SeqCst);

                let whitelisted = crate::whitelist::is_active();
                if crate::whitelist::take_just_ended()
                    && REMAINING_SECONDS.load(Ordering::SeqCst) <= 0
                {
                    // Lesson mode ran out while there is no time left: lock again
                    let msg = database::get_blocking_message();
                    crate::blocking::show_blocking_overlay(&msg);
                }

                if whitelisted {
                    // Lesson mode: nothing is counted, just redraw
                } else if paused {
                    // Timer is manually paused - increment pause duration instead
                    let duration = CURRENT_PAUSE_DURATION.fetch_add(1, Ordering::SeqCst) + 1;
                    let max_duration = get_max_pause_duration();

                    // Check if max pause duration reached
                    if duration >= max_duration {
                        // Auto-resume
                        force_resume();
                    }
                } else if idle_paused {
                    // Timer is idle-paused - don't decrement time, don't track session time
                    // Just redraw to keep the display updated
                } else {
                    // Timer is running normally
                    let current = REMAINING_SECONDS.load(Ordering::SeqCst);
                    if current > 0 {
                        let new_time = current - 1;
                        REMAINING_SECONDS.store(new_time, Ordering::SeqCst);

                        // Increment session active time
                        SESSION_ACTIVE_SECONDS.fetch_add(1, Ordering::SeqCst);

                        // Save to database periodically (every 30 seconds)
                        if new_time % 30 == 0 {
                            database::save_remaining_time(new_time);
                            // Also save session active time
                            let active = SESSION_ACTIVE_SECONDS.load(Ordering::SeqCst);
                            database::save_session_active_time(active);
                        }

                        // Check for warning 1 (e.g., 10 minutes remaining)
                        let (warn1_mins, warn1_msg) = database::get_warning_config(1);
                        if new_time == (warn1_mins * 60) as i32 {
                            crate::overlay::show_overlay(&warn1_msg, 10);
                        }

                        // Check for warning 2 (e.g., 5 minutes remaining)
                        let (warn2_mins, warn2_msg) = database::get_warning_config(2);
                        if new_time == (warn2_mins * 60) as i32 {
                            crate::overlay::show_overlay(&warn2_msg, 10);
                        }

                        // Trigger blocking overlay when time reaches 0
                        if new_time == 0 {
                            let msg = database::get_blocking_message();
                            crate::blocking::show_blocking_overlay(&msg);
                        }
                    }
                }

                // Always check idle state (even during manual pause, to track transitions)
                check_idle_state();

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
