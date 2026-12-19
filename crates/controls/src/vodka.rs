//! VODKA (a larp-based host) has a keyboard and mouse mode of its own: a
//! pretend controller from the keys, mouse look and its own bindings. It
//! changes the same places in the game as falsekeys, so with falsekeys it has
//! to be off. One line of VODKA's bindings file does that: `Enabled = 0`.
//!
//! VODKA's launcher hands the game the bindings file it really uses in
//! `LARP_MNK_BINDINGS` (unless the launcher's settings picked another file,
//! that is the `bindings.ini` in the game folder). At start falsekeys reads
//! that file: when the mode is on it writes `Enabled = 0` and logs that one
//! restart is needed, because VODKA reads the file before the game starts.
//!
//! Adapted from truekeys' `crates/controls/src/vodka.rs`
//! (https://github.com/FiveNine/truekeys, GPL-3.0) by FiveNine: the same edit
//! and the same rule that the last `Enabled` line counts. truekeys is
//! credited in NOTICE.

pub const NOTE: &str = "# falsekeys; before: ";
pub const UNSET: &str = "not set";

/// VODKA's on / off words (its `parse_flag`); `None`: neither.
pub fn flag(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "1" | "on" | "true" | "yes" => Some(true),
        "0" | "off" | "false" | "no" => Some(false),
        _ => None,
    }
}

/// The last `Enabled` line: its index and value (without a comment), if any.
fn enabled_line(lines: &[&str]) -> Option<(usize, String)> {
    lines.iter().enumerate().rev().find_map(|(i, l)| {
        let code = l.split('#').next().unwrap_or("").trim();
        let (k, v) = code.split_once('=')?;
        k.trim()
            .eq_ignore_ascii_case("Enabled")
            .then(|| (i, v.trim().to_string()))
    })
}

/// Whether VODKA's own keyboard mode is on in this file (it is unless a line
/// says otherwise).
pub fn mode_on(text: &str) -> bool {
    let lines: Vec<&str> = text.trim_start_matches('\u{FEFF}').lines().collect();
    enabled_line(&lines).is_none_or(|(_, v)| flag(&v) != Some(false))
}

/// The file with VODKA's own keyboard mode off; `None` when it is off already.
pub fn switch_off(text: &str) -> Option<String> {
    if !mode_on(text) {
        return None;
    }
    let bom = if text.starts_with('\u{FEFF}') { "\u{FEFF}" } else { "" };
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text[bom.len()..].lines().map(String::from).collect();
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    match enabled_line(&refs) {
        Some((i, _)) => lines[i] = format!("Enabled = 0  {NOTE}{}", lines[i].trim_end()),
        None => lines.insert(0, format!("Enabled = 0  {NOTE}{UNSET}")),
    }
    let mut out = String::from(bom);
    for l in lines {
        out.push_str(&l);
        out.push_str(eol);
    }
    Some(out)
}

/// The file with falsekeys' lines put back as they were (`None`: none of ours).
pub fn switch_back(text: &str) -> Option<String> {
    if !text.contains(NOTE) {
        return None;
    }
    let bom = if text.starts_with('\u{FEFF}') { "\u{FEFF}" } else { "" };
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out = String::from(bom);
    for l in text[bom.len()..].lines() {
        match l.split_once(NOTE) {
            Some((_, before)) if before.trim() == UNSET => {}
            Some((_, before)) => {
                out.push_str(before);
                out.push_str(eol);
            }
            None => {
                out.push_str(l);
                out.push_str(eol);
            }
        }
    }
    Some(out)
}

/// What the start-up check found.
#[derive(Debug, PartialEq)]
pub enum Found {
    /// `LARP_MNK=0` has the mode off, or the game was not started by VODKA.
    NoFile,
    /// The mode is off in the file.
    Off,
    /// The mode was on; switched off in the file: it applies after a restart.
    SwitchedOff,
    /// The mode is on and the file could not be written.
    On,
}

/// Checks a bindings file's text and returns the new text when it has to be
/// switched off. Split out from the file work for tests.
pub fn check_text(text: &str) -> (Found, Option<String>) {
    if !mode_on(text) {
        return (Found::Off, None);
    }
    match switch_off(text) {
        Some(new) => (Found::SwitchedOff, Some(new)),
        None => (Found::Off, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round(text: &str) -> String {
        let off = switch_off(text).expect("was on");
        assert!(!mode_on(&off), "{off}");
        assert_eq!(switch_off(&off), None, "a second time changes nothing");
        assert_eq!(switch_back(&off).as_deref(), Some(text), "{off}");
        off
    }

    #[test]
    fn the_mode_goes_off_and_back() {
        let off = round("Sensitivity = 0.135\nEnabled = 1\nMoveUp = W\n");
        assert_eq!(off, "Sensitivity = 0.135\nEnabled = 0  # falsekeys; before: Enabled = 1\nMoveUp = W\n");
        let off = round("MoveUp = W\n");
        assert!(off.starts_with("Enabled = 0  # falsekeys; before: not set\n"));
        round("");
        let off = round("\u{FEFF}Enabled = on # mine\r\nA = Space\r\n");
        assert!(off.starts_with("\u{FEFF}Enabled = 0") && off.contains("\r\nA = Space\r\n"));
    }

    #[test]
    fn the_last_enabled_counts() {
        assert!(!mode_on("Enabled = 1\nenabled = OFF\n"));
        assert!(mode_on("Enabled = 0\nENABLED = yes\n"));
        let off = round("Enabled = 0\nEnabled = 1\n");
        assert!(off.starts_with("Enabled = 0\nEnabled = 0  # falsekeys"));
    }

    #[test]
    fn the_users_own_off_stays() {
        let mine = "Enabled = 0 # I use falsekeys\n";
        assert_eq!(switch_off(mine), None);
        assert_eq!(switch_back(mine), None);
        assert!(mode_on("# Enabled = 0\nMoveUp = W\n"));
    }

    #[test]
    fn check_text_reports_switching_off() {
        let (found, new) = check_text("Enabled = 1\n");
        assert_eq!(found, Found::SwitchedOff);
        assert!(new.unwrap().contains("Enabled = 0"));
        let (found, new) = check_text("Enabled = 0\n");
        assert_eq!(found, Found::Off);
        assert!(new.is_none());
    }
}
