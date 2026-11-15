//! Offline one-time codes (RFC 6238 TOTP, HMAC-SHA1, 6 digits, 30 s step).
//!
//! The parent adds the secret to any authenticator app (Google Authenticator,
//! Aegis, 2FAS, ...). When the Telegram bot is unreachable the child types the
//! current 6-digit code on the lock screen instead of the passcode, so the
//! real passcode never has to be shared.
//!
//! * Each code works only once: the last accepted time-step is stored and any
//!   step <= that value is rejected (this also stops going back in time).
//! * A tolerance of +-1 step (about 90 s total) covers typing delay and small
//!   clock differences between the phone and the PC.

use hmac::{Hmac, Mac};
use sha1::Sha1;

use crate::database;

pub const STEP_SECONDS: u64 = 30;
const DIGITS: u32 = 6;
const SECRET_BYTES: usize = 20; // 160 bit, as recommended by RFC 4226
const KEY_SECRET: &str = "offline_secret";
const KEY_LAST_STEP: &str = "offline_last_step";

// ---------------------------------------------------------------------------
// Pure functions (unit-tested below)
// ---------------------------------------------------------------------------

/// RFC 4226 HOTP with a 6-digit result.
fn hotp(secret: &[u8], counter: u64) -> u32 {
    let mut mac = <Hmac<Sha1> as Mac>::new_from_slice(secret).expect("HMAC accepts any key size");
    mac.update(&counter.to_be_bytes());
    let hash = mac.finalize().into_bytes();

    let offset = (hash[hash.len() - 1] & 0x0f) as usize;
    let bin = ((hash[offset] as u32 & 0x7f) << 24)
        | ((hash[offset + 1] as u32) << 16)
        | ((hash[offset + 2] as u32) << 8)
        | (hash[offset + 3] as u32);
    bin % 10u32.pow(DIGITS)
}

/// Time-step number for a Unix timestamp.
fn step_for(unix_time: u64) -> u64 {
    unix_time / STEP_SECONDS
}

/// The code shown by an authenticator app at `unix_time`.
#[allow(dead_code)] // used by the tests
pub fn code_at(secret: &[u8], unix_time: u64) -> String {
    format!("{:0width$}", hotp(secret, step_for(unix_time)), width = DIGITS as usize)
}

/// Check `input` against the steps around `unix_time`.
/// Returns the accepted step (the caller must store it) or `None`.
fn check_code(secret: &[u8], last_used_step: u64, unix_time: u64, input: &str) -> Option<u64> {
    let input = input.trim();
    if input.len() != DIGITS as usize || !input.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let now = step_for(unix_time);
    // Oldest first, so a code is matched to the earliest valid step.
    for step in now.saturating_sub(1)..=now + 1 {
        if step > last_used_step && code_at_step(secret, step) == input {
            return Some(step);
        }
    }
    None
}

fn code_at_step(secret: &[u8], step: u64) -> String {
    format!("{:0width$}", hotp(secret, step), width = DIGITS as usize)
}

const B32: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

/// RFC 4648 Base32 without padding (what authenticator apps expect).
pub fn base32_encode(data: &[u8]) -> String {
    let mut out = String::new();
    let (mut buffer, mut bits) = (0u32, 0u32);
    for &byte in data {
        buffer = (buffer << 8) | byte as u32;
        bits += 8;
        while bits >= 5 {
            out.push(B32[((buffer >> (bits - 5)) & 31) as usize] as char);
            bits -= 5;
        }
    }
    if bits > 0 {
        out.push(B32[((buffer << (5 - bits)) & 31) as usize] as char);
    }
    out
}

pub fn base32_decode(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let (mut buffer, mut bits) = (0u32, 0u32);
    for c in s.bytes().filter(|c| *c != b' ' && *c != b'=') {
        let v = B32.iter().position(|&x| x == c.to_ascii_uppercase())? as u32;
        buffer = (buffer << 5) | v;
        bits += 5;
        if bits >= 8 {
            out.push((buffer >> (bits - 8)) as u8);
            bits -= 8;
        }
    }
    Some(out)
}

/// Insert a space every 4 characters so the key is easier to type.
pub fn format_secret(secret_b32: &str) -> String {
    secret_b32
        .as_bytes()
        .chunks(4)
        .map(|c| std::str::from_utf8(c).unwrap_or(""))
        .collect::<Vec<_>>()
        .join(" ")
}

// ---------------------------------------------------------------------------
// Storage / system glue
// ---------------------------------------------------------------------------

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Base32 secret, created on first use.
pub fn get_or_create_secret() -> String {
    if let Some(s) = database::get_setting(KEY_SECRET) {
        if base32_decode(&s).map(|b| b.len() >= 10).unwrap_or(false) {
            return s;
        }
    }
    regenerate_secret()
}

/// Create a new secret; the old one (and any app entry for it) stops working.
pub fn regenerate_secret() -> String {
    let mut bytes = [0u8; SECRET_BYTES];
    if getrandom::getrandom(&mut bytes).is_err() {
        // Extremely unlikely on Windows; never fall back to a weak secret.
        return String::new();
    }
    let secret = base32_encode(&bytes);
    database::set_setting(KEY_SECRET, &secret);
    database::set_setting(KEY_LAST_STEP, "0");
    secret
}

/// Verify a code typed on the lock screen and mark it as used.
pub fn verify_and_consume(input: &str) -> bool {
    // Offline codes are opt-in: nothing is accepted until a secret exists.
    let Some(secret_b32) = database::get_setting(KEY_SECRET) else {
        return false;
    };
    let Some(secret) = base32_decode(&secret_b32) else {
        return false;
    };
    let last = database::get_setting(KEY_LAST_STEP)
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0);

    match check_code(&secret, last, unix_now(), input) {
        Some(step) => {
            database::set_setting(KEY_LAST_STEP, &step.to_string());
            true
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RFC_SECRET: &[u8] = b"12345678901234567890";

    #[test]
    fn rfc6238_vectors_6_digits() {
        // RFC 6238 appendix B (SHA-1), last 6 digits of the 8-digit values
        assert_eq!(code_at(RFC_SECRET, 59), "287082");
        assert_eq!(code_at(RFC_SECRET, 1111111109), "081804");
        assert_eq!(code_at(RFC_SECRET, 1111111111), "050471");
        assert_eq!(code_at(RFC_SECRET, 1234567890), "005924");
        assert_eq!(code_at(RFC_SECRET, 2000000000), "279037");
    }

    #[test]
    fn code_is_zero_padded() {
        assert_eq!(code_at(RFC_SECRET, 1234567890).len(), 6);
    }

    #[test]
    fn base32_roundtrip_and_known_value() {
        assert_eq!(base32_encode(RFC_SECRET), "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ");
        // lower case and spaces are tolerated when the key is typed by hand
        assert_eq!(base32_decode("GEZD GNBV gy3t QOJQ GEZD GNBV GY3T QOJQ").unwrap(), RFC_SECRET);
        let data: Vec<u8> = (0..=255).collect();
        assert_eq!(base32_decode(&base32_encode(&data)).unwrap(), data);
        assert!(base32_decode("not*base32").is_none());
    }

    #[test]
    fn accepts_current_and_neighbour_steps() {
        let t = 1_700_000_000;
        assert!(check_code(RFC_SECRET, 0, t, &code_at(RFC_SECRET, t)).is_some());
        assert!(check_code(RFC_SECRET, 0, t, &code_at(RFC_SECRET, t - 30)).is_some());
        assert!(check_code(RFC_SECRET, 0, t, &code_at(RFC_SECRET, t + 30)).is_some());
    }

    #[test]
    fn rejects_old_future_and_garbage() {
        let t = 1_700_000_000;
        assert!(check_code(RFC_SECRET, 0, t, &code_at(RFC_SECRET, t - 120)).is_none());
        assert!(check_code(RFC_SECRET, 0, t, &code_at(RFC_SECRET, t + 120)).is_none());
        assert!(check_code(RFC_SECRET, 0, t, "").is_none());
        assert!(check_code(RFC_SECRET, 0, t, "12345").is_none());
        assert!(check_code(RFC_SECRET, 0, t, "1234567").is_none());
        assert!(check_code(RFC_SECRET, 0, t, "12a456").is_none());
    }

    #[test]
    fn code_is_single_use() {
        let t = 1_700_000_000;
        let code = code_at(RFC_SECRET, t);
        let step = check_code(RFC_SECRET, 0, t, &code).expect("first use accepted");
        // same code again, with the stored step: rejected, also a bit later
        assert!(check_code(RFC_SECRET, step, t, &code).is_none());
        assert!(check_code(RFC_SECRET, step, t + 30, &code).is_none());
        // an older code than the one used is rejected as well
        let older = code_at(RFC_SECRET, t - 30);
        assert!(check_code(RFC_SECRET, step, t, &older).is_none());
    }

    #[test]
    fn wrong_secret_is_rejected() {
        let t = 1_700_000_000;
        let other = b"abcdefghijklmnopqrst";
        assert!(check_code(RFC_SECRET, 0, t, &code_at(other, t)).is_none());
    }

    #[test]
    fn format_secret_groups_by_four() {
        assert_eq!(format_secret("ABCDEFGHIJ"), "ABCD EFGH IJ");
    }
}
