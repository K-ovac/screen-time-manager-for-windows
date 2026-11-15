//! Restrict the app to one Windows account.
//!
//! The settings database lives in each user's own `%LOCALAPPDATA%`, so a
//! setting stored there would be empty in the parent's profile and could never
//! stop the app from starting there. The allowed account is therefore read
//! from places that are shared by all profiles:
//!
//!   1. the command line:   `screen-time-manager.exe --user kid`
//!   2. the machine-wide file `%ProgramData%\ScreenTimeManager\allowed_user.txt`
//!      (first non-empty line, e.g. `kid` or `PC-NAME\kid`)
//!
//! If neither is present the app behaves as before (runs for everybody).
//! If the account name cannot be read the app also keeps running: a parental
//! control that silently disables itself is worse than one that runs once too
//! often.

use std::path::PathBuf;

/// Name of the signed-in Windows account (`GetUserNameW`), e.g. `kid`.
#[cfg(windows)]
pub fn current_username() -> Option<String> {
    use windows::{core::PWSTR, Win32::System::WindowsProgramming::GetUserNameW};

    const UNLEN: usize = 256; // max user name length, without the terminator
    let mut buf = [0u16; UNLEN + 1];
    let mut len = buf.len() as u32;
    unsafe {
        GetUserNameW(PWSTR(buf.as_mut_ptr()), &mut len).ok()?;
    }
    // `len` includes the terminating NUL
    let name = String::from_utf16_lossy(&buf[..(len as usize).saturating_sub(1)]);
    if name.is_empty() { None } else { Some(name) }
}

#[cfg(not(windows))]
pub fn current_username() -> Option<String> {
    None
}

fn config_file() -> Option<PathBuf> {
    std::env::var_os("ProgramData")
        .map(|p| PathBuf::from(p).join("ScreenTimeManager").join("allowed_user.txt"))
}

/// `--user NAME` or `--user=NAME`
fn parse_user_arg<I: IntoIterator<Item = String>>(args: I) -> Option<String> {
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        if a == "--user" {
            return it.next().map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        }
        if let Some(v) = a.strip_prefix("--user=") {
            let v = v.trim().to_string();
            return if v.is_empty() { None } else { Some(v) };
        }
    }
    None
}

/// First non-empty line of the config file (BOM tolerated: PowerShell 5 writes one).
fn parse_config_text(text: &str) -> Option<String> {
    text.trim_start_matches('\u{feff}')
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(str::to_string)
}

fn configured_user() -> Option<String> {
    if let Some(u) = parse_user_arg(std::env::args().skip(1)) {
        return Some(u);
    }
    let text = std::fs::read_to_string(config_file()?).ok()?;
    parse_config_text(&text)
}

/// Case-insensitive; a `DOMAIN\user` prefix in the config is ignored.
fn names_match(allowed: &str, current: &str) -> bool {
    let strip = |s: &str| s.trim().rsplit('\\').next().unwrap_or("").to_lowercase();
    let a = strip(allowed);
    !a.is_empty() && a == strip(current)
}

/// Decide whether this process may run for the signed-in account.
fn decide(allowed: Option<&str>, current: Option<&str>) -> bool {
    match (allowed, current) {
        (Some(a), Some(c)) => names_match(a, c),
        _ => true, // nothing configured, or name unknown: keep running
    }
}

/// `false` means: this is not the child's account, the caller should exit.
pub fn is_allowed_user() -> bool {
    decide(configured_user().as_deref(), current_username().as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parses_cli_arg() {
        assert_eq!(parse_user_arg(v(&["--user", "kid"])), Some("kid".into()));
        assert_eq!(parse_user_arg(v(&["--user=kid"])), Some("kid".into()));
        assert_eq!(parse_user_arg(v(&["--other", "--user", " kid "])), Some("kid".into()));
        assert_eq!(parse_user_arg(v(&["--user"])), None);
        assert_eq!(parse_user_arg(v(&["--user="])), None);
        assert_eq!(parse_user_arg(v(&[])), None);
    }

    #[test]
    fn parses_config_text() {
        assert_eq!(parse_config_text("kid\r\n"), Some("kid".into()));
        assert_eq!(parse_config_text("\u{feff}kid"), Some("kid".into()));
        assert_eq!(parse_config_text("\n  \n PC\\kid \nignored"), Some("PC\\kid".into()));
        assert_eq!(parse_config_text("  \n"), None);
    }

    #[test]
    fn matches_names() {
        assert!(names_match("kid", "Kid"));
        assert!(names_match("PC-1\\kid", "kid"));
        assert!(names_match("Миша", "миша"));
        assert!(!names_match("kid", "parent"));
        assert!(!names_match("kid", "kid2"));
        assert!(!names_match("", "kid"));
    }

    #[test]
    fn decision_table() {
        assert!(decide(None, Some("parent"))); // not configured: unchanged behaviour
        assert!(decide(Some("kid"), None)); // unknown user: fail open
        assert!(decide(Some("kid"), Some("KID")));
        assert!(!decide(Some("kid"), Some("parent")));
    }
}
