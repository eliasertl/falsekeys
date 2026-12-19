//! falsekeys-controls: platform-independent logic shared by the falsekeys DLL.
//!
//! This crate holds code that can be tested on any machine without the game:
//!
//! - [`json`]: a small JSON reader and writer (no external crates);
//! - [`actions`]: the action table with labels and default keys;
//! - [`settings`]: the `keybinds.json` settings file (schema version 1);
//! - [`rebind`]: rebind commands from the Keybinds page;
//! - [`status`]: the payloads the DLL writes for the VISE Keybinds page;
//! - [`keymap`]: key names from `keybinds.json` to input codes;
//! - [`game_actions`]: which game input actions each action id drives;
//! - [`input`]: compiles the active profile into per-key bindings;
//! - [`vodka`]: switches VODKA's own keyboard mode off so the two do not fight.
//!
//! falsekeys is licensed GPL-3.0-only; see the repository LICENSE and NOTICE
//! files.

pub mod actions;
pub mod game_actions;
pub mod input;
pub mod json;
pub mod keymap;
pub mod rebind;
pub mod settings;
pub mod status;
pub mod vodka;
