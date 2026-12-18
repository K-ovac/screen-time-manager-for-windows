//! Detect whether media is currently playing.
//!
//! Only a boolean is exposed; no titles, URLs or process names are read.
//! The primary check uses WinRT's `GlobalSystemMediaTransportControlsSessionManager`.
//! If that is unavailable, it falls back to Core Audio (`IAudioSessionManager2` +
//! `IAudioMeterInformation`). Any API error simply means "not playing", which
//! preserves the old idle-pause behaviour.

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use windows::{
    core::Result as WinResult,
    Media::Control::{
        GlobalSystemMediaTransportControlsSessionManager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus,
    },
    Win32::{
        Media::Audio::{
            AudioSessionStateActive, Endpoints::IAudioMeterInformation, IAudioSessionManager2,
            IMMDeviceEnumerator, MMDeviceEnumerator, eConsole, eRender,
        },
        System::{
            Com::{CLSCTX_ALL, CoCreateInstance},
            WinRT::{RO_INIT_MULTITHREADED, RoInitialize},
        },
    },
};

static MEDIA_PLAYING: AtomicBool = AtomicBool::new(false);

/// How often the background thread refreshes the cached state (seconds).
const POLL_INTERVAL_SECS: u64 = 4;

thread_local! {
    static RUNTIME_INITIALIZED: Cell<bool> = const { Cell::new(false) };
}

fn ensure_runtime_initialized() {
    RUNTIME_INITIALIZED.with(|initialized| {
        if !initialized.get() {
            unsafe {
                // RPC_E_CHANGED_MODE is harmless: the thread already has COM initialized.
                let _ = RoInitialize(RO_INIT_MULTITHREADED);
            }
            initialized.set(true);
        }
    });
}

/// Start the background polling thread. Must be called once from a non-UI thread.
pub fn start_monitor() {
    std::thread::spawn(|| {
        loop {
            let playing = is_media_playing();
            MEDIA_PLAYING.store(playing, Ordering::SeqCst);
            std::thread::sleep(Duration::from_secs(POLL_INTERVAL_SECS));
        }
    });
}

/// Last polled media state (safe to call from the UI thread).
pub fn is_media_playing_cached() -> bool {
    MEDIA_PLAYING.load(Ordering::SeqCst)
}

/// Check whether any media session is currently playing.
pub fn is_media_playing() -> bool {
    ensure_runtime_initialized();

    if let Ok(true) = winrt_media_playing() {
        return true;
    }

    if let Ok(true) = core_audio_playing() {
        return true;
    }

    false
}

fn winrt_media_playing() -> WinResult<bool> {
    let manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()?.get()?;
    let sessions = manager.GetSessions()?;
    let count = sessions.Size()?;

    for index in 0..count {
        let Ok(session) = sessions.GetAt(index) else {
            continue;
        };
        let Ok(info) = session.GetPlaybackInfo() else {
            continue;
        };
        if let Ok(status) = info.PlaybackStatus() {
            if status == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing {
                return Ok(true);
            }
        }
    }

    Ok(false)
}

fn core_audio_playing() -> WinResult<bool> {
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole)?;

        let manager: IAudioSessionManager2 = device.Activate(CLSCTX_ALL, None)?;
        let sessions = manager.GetSessionEnumerator()?;
        let count = sessions.GetCount()?;

        let mut has_active_session = false;
        for index in 0..count {
            let Ok(control) = sessions.GetSession(index) else {
                continue;
            };
            if let Ok(state) = control.GetState() {
                if state == AudioSessionStateActive {
                    has_active_session = true;
                    break;
                }
            }
        }

        if !has_active_session {
            return Ok(false);
        }

        let meter: IAudioMeterInformation = device.Activate(CLSCTX_ALL, None)?;
        let peak = meter.GetPeakValue()?;
        Ok(peak > 0.0001)
    }
}
