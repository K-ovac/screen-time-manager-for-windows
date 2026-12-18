//! Startup notification banner for Learning mode.
//!
//! Always-on-top, does not steal focus, auto-hides after ~10 seconds and has a
//! "Personal Time" button for the child.

use std::mem::zeroed;
use std::sync::atomic::{AtomicPtr, Ordering};
use windows::{
    core::{w, PCWSTR},
    Win32::{
        Foundation::{COLORREF, HWND, HMODULE, LPARAM, LRESULT, RECT, WPARAM},
        Graphics::Gdi::{
            BeginPaint, CreateFontW, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint, FillRect,
            InvalidateRect, SelectObject, SetBkMode, SetTextColor, DT_LEFT, DT_VCENTER,
            DT_WORDBREAK, FW_BOLD, FW_NORMAL, PAINTSTRUCT, TRANSPARENT,
        },
        UI::WindowsAndMessaging::*,
    },
};

use crate::i18n;
use crate::mode::{self, Mode};
use crate::dpi::scale;

pub static BANNER_HWND: AtomicPtr<std::ffi::c_void> = AtomicPtr::new(std::ptr::null_mut());

const TIMER_BANNER_HIDE: usize = 20;
const ID_BANNER_PERSONAL: i32 = 4001;
const COLOR_BANNER_BG: u32 = 0x00332200; // Same dark blue-ish tone as the panel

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

pub unsafe fn register_banner_class(hinstance: HMODULE) {
    let class_name = w!("ScreenTimeBannerClass");
    let wnd_class = WNDCLASSW {
        style: CS_HREDRAW | CS_VREDRAW,
        lpfnWndProc: Some(banner_proc),
        hInstance: hinstance.into(),
        lpszClassName: class_name,
        hbrBackground: CreateSolidBrush(COLORREF(COLOR_BANNER_BG)),
        ..zeroed()
    };
    if RegisterClassW(&wnd_class) == 0 {
        panic!("Failed to register banner window class");
    }
}

pub unsafe fn create_banner_window(hinstance: HMODULE) {
    let width = scale(420);
    let height = scale(88);
    let work = work_area();
    let x = work.right - width - scale(20);
    // Sit just above the mini overlay, bottom-right.
    let y = work.bottom - scale(110) - scale(38) - scale(10) - height;

    let ex_style = WS_EX_TOPMOST | WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
    let hwnd = CreateWindowExW(
        ex_style,
        w!("ScreenTimeBannerClass"),
        w!("Screen Time"),
        WS_POPUP,
        x,
        y,
        width,
        height,
        None,
        None,
        hinstance,
        None,
    )
    .expect("Failed to create banner window");

    let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 240, LWA_ALPHA);

    let btn_font = CreateFontW(
        scale(14), 0, 0, 0, FW_BOLD.0 as i32, 0, 0, 0, 0, 0, 0, 5, 0, w!("Segoe UI"),
    );
    let btn_text = i18n::wide("banner.personal_button");
    let btn_width = scale(120);
    let btn_height = scale(32);
    let btn_x = width - btn_width - scale(12);
    let btn_y = (height - btn_height) / 2;
    let btn = CreateWindowExW(
        WINDOW_EX_STYLE(0),
        w!("BUTTON"),
        PCWSTR(btn_text.as_ptr()),
        WS_CHILD | WS_VISIBLE | WINDOW_STYLE(BS_PUSHBUTTON as u32),
        btn_x,
        btn_y,
        btn_width,
        btn_height,
        hwnd,
        HMENU(ID_BANNER_PERSONAL as _),
        hinstance,
        None,
    );
    if let Ok(h) = btn {
        SendMessageW(h, WM_SETFONT, WPARAM(btn_font.0 as usize), LPARAM(1));
    }
    let _ = DeleteObject(btn_font);

    BANNER_HWND.store(hwnd.0, Ordering::SeqCst);
}

pub unsafe fn show_learning_banner() {
    let hwnd = HWND(BANNER_HWND.load(Ordering::SeqCst));
    if hwnd.0.is_null() {
        return;
    }
    let _ = InvalidateRect(hwnd, None, true);
    let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    let _ = SetWindowPos(
        hwnd,
        HWND_TOPMOST,
        0, 0, 0, 0,
        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
    );
    let _ = SetTimer(hwnd, TIMER_BANNER_HIDE, 10_000, None);
}

pub unsafe fn hide_banner() {
    let hwnd = HWND(BANNER_HWND.load(Ordering::SeqCst));
    if hwnd.0.is_null() {
        return;
    }
    let _ = KillTimer(hwnd, TIMER_BANNER_HIDE);
    let _ = ShowWindow(hwnd, SW_HIDE);
}

unsafe extern "system" fn banner_proc(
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

            let bg = CreateSolidBrush(COLORREF(COLOR_BANNER_BG));
            FillRect(hdc, &rect, bg);
            let _ = DeleteObject(bg);

            let font = CreateFontW(
                scale(14), 0, 0, 0, FW_NORMAL.0 as i32, 0, 0, 0, 0, 0, 0, 5, 0, w!("Segoe UI"),
            );
            let old = SelectObject(hdc, font);
            SetBkMode(hdc, TRANSPARENT);
            SetTextColor(hdc, COLORREF(crate::constants::COLOR_TEXT_WHITE));

            let mut text_rect = RECT {
                left: scale(14),
                top: scale(8),
                right: rect.right - scale(144),
                bottom: rect.bottom - scale(8),
            };
            let mut text: Vec<u16> = i18n::t("banner.learning_mode").encode_utf16().collect();
            DrawTextW(
                hdc,
                &mut text,
                &mut text_rect,
                DT_LEFT | DT_VCENTER | DT_WORDBREAK,
            );

            SelectObject(hdc, old);
            let _ = DeleteObject(font);
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_TIMER => {
            if wparam.0 == TIMER_BANNER_HIDE {
                hide_banner();
            }
            LRESULT(0)
        }
        WM_COMMAND => {
            let id = (wparam.0 & 0xFFFF) as i32;
            let notification = ((wparam.0 >> 16) & 0xFFFF) as u32;
            if id == ID_BANNER_PERSONAL && notification == BN_CLICKED as u32 {
                mode::switch_to(Mode::Personal);
                hide_banner();
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
