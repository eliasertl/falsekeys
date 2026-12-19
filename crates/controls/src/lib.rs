//! falsekeys-controls: platform-independent logic shared by the falsekeys DLL.
//!
//! This crate holds code that can be tested on any machine without the game:
//!
//! - [`json`]: a small JSON reader and writer (no external crates);
//! - [`actions`]: the action table with labels and default keys;
//! - [`settings`]: the `keybinds.json` settings file (schema version 1);
//! - [`rebind`]: rebind commands from the Keybinds page;
//! - [`status`]: the payloads the DLL writes for the VISE Keybinds page.
//!
//! Real input handling (reading the keyboard and mouse, sending game control
//! actions) comes here in a later step. falsekeys is licensed GPL-3.0-only;
//! see the repository LICENSE and NOTICE files.

pub mod actions;
pub mod json;
pub mod rebind;
pub mod settings;
pub mod status;
