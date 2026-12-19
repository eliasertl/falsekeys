//! Key names used in `keybinds.json` and their Windows input codes.
//!
//! The names match `VK_NAMES` in `lua/falsekeys.luau`, so a key captured on
//! the Keybinds page resolves to the same code the DLL reads. Mouse buttons
//! use the Windows virtual-key codes 1, 2, 4, 5 and 6; the wheel has its own
//! codes just above the virtual keys (as in truekeys' config).

/// Mouse wheel notches, after the virtual keys.
pub const WHEEL_UP: u16 = 0x100;
pub const WHEEL_DOWN: u16 = 0x101;

/// Names besides single letters/digits and F1-F24, lower case for matching.
const NAMED: &[(&str, u16)] = &[
    ("left click", 0x01),
    ("right click", 0x02),
    ("middle click", 0x04),
    ("mouse 4", 0x05),
    ("mouse 5", 0x06),
    ("wheel up", WHEEL_UP),
    ("wheel down", WHEEL_DOWN),
    ("backspace", 0x08),
    ("tab", 0x09),
    ("enter", 0x0D),
    ("pause", 0x13),
    ("caps lock", 0x14),
    ("esc", 0x1B),
    ("escape", 0x1B),
    ("space", 0x20),
    ("page up", 0x21),
    ("page down", 0x22),
    ("end", 0x23),
    ("home", 0x24),
    ("left arrow", 0x25),
    ("up arrow", 0x26),
    ("right arrow", 0x27),
    ("down arrow", 0x28),
    ("insert", 0x2D),
    ("delete", 0x2E),
    ("num 0", 0x60),
    ("num 1", 0x61),
    ("num 2", 0x62),
    ("num 3", 0x63),
    ("num 4", 0x64),
    ("num 5", 0x65),
    ("num 6", 0x66),
    ("num 7", 0x67),
    ("num 8", 0x68),
    ("num 9", 0x69),
    ("num *", 0x6A),
    ("num +", 0x6B),
    ("num -", 0x6D),
    ("num .", 0x6E),
    ("num /", 0x6F),
    ("num lock", 0x90),
    ("scroll lock", 0x91),
    ("left shift", 0xA0),
    ("right shift", 0xA1),
    ("left ctrl", 0xA2),
    ("right ctrl", 0xA3),
    ("left alt", 0xA4),
    ("right alt", 0xA5),
    (";", 0xBA),
    ("=", 0xBB),
    (",", 0xBC),
    ("-", 0xBD),
    (".", 0xBE),
    ("/", 0xBF),
    ("`", 0xC0),
    ("[", 0xDB),
    ("\\", 0xDC),
    ("]", 0xDD),
    ("'", 0xDE),
];

/// Resolves a key name from `keybinds.json` to its input code.
pub fn key_code(name: &str) -> Option<u16> {
    let name = name.trim();
    let bytes = name.as_bytes();
    if bytes.len() == 1 && bytes[0].is_ascii_alphanumeric() {
        return Some(u16::from(bytes[0].to_ascii_uppercase()));
    }
    if let Some(rest) = name.strip_prefix(['F', 'f']) {
        if let Ok(n) = rest.parse::<u16>() {
            if (1..=24).contains(&n) {
                return Some(0x6F + n);
            }
        }
    }
    let lower = name.to_ascii_lowercase();
    NAMED
        .iter()
        .find(|(n, _)| *n == lower)
        .map(|&(_, code)| code)
}

/// Whether `code` is a mouse button read from Windows, not the game's keyboard table.
pub fn is_mouse_button(code: u16) -> bool {
    matches!(code, 0x01 | 0x02 | 0x04 | 0x05 | 0x06)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_names_from_the_keybinds_screen() {
        assert_eq!(key_code("A"), Some(0x41));
        assert_eq!(key_code("a"), Some(0x41));
        assert_eq!(key_code("7"), Some(0x37));
        assert_eq!(key_code("F14"), Some(0x7D));
        assert_eq!(key_code("Left Click"), Some(0x01));
        assert_eq!(key_code("Right Click"), Some(0x02));
        assert_eq!(key_code("Middle Click"), Some(0x04));
        assert_eq!(key_code("Mouse 4"), Some(0x05));
        assert_eq!(key_code("Mouse 5"), Some(0x06));
        assert_eq!(key_code("Wheel Up"), Some(WHEEL_UP));
        assert_eq!(key_code("Wheel Down"), Some(WHEEL_DOWN));
        assert_eq!(key_code("Left Shift"), Some(0xA0));
        assert_eq!(key_code("Left Ctrl"), Some(0xA2));
        assert_eq!(key_code("Left Arrow"), Some(0x25));
        assert_eq!(key_code("Num 8"), Some(0x68));
        assert_eq!(key_code("Caps Lock"), Some(0x14));
        assert_eq!(key_code("Num ."), Some(0x6E));
        assert_eq!(key_code(";"), Some(0xBA));
    }

    #[test]
    fn rejects_unknown_names() {
        assert_eq!(key_code(""), None);
        assert_eq!(key_code("Not A Key"), None);
        assert_eq!(key_code("F25"), None);
    }
}
