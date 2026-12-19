# ROADMAP

Ordered future work. Items are small enough to build, test in the game and
push one at a time. Update this file when an item is done or changes.

1. **Full Keybinds screen (tabs and groups with action rows)** — done: tabs
   Vehicles, On Foot, Menus & UI and Settings with groups and read-only rows
   like `Move Left: A`; Settings shows the profile and plugin version.
2. **Action table and default bindings** — done: `crates/controls/src/actions.rs`
   has 151 actions covering every binding of truekeys' default `truekeys.ini`
   and control map (on foot, aiming, weapon wheel, vehicles, bicycle, boat,
   aircraft, parachute, lockpicking minigames, menus & map); the Keybinds page
   lists the same ids and groups.
3. **Port truekeys' input handling** — keyboard and mouse reading, sending the
   game's own control actions (GPL-3.0, credit truekeys).
4. **Multiple keys per action** — one action can hold several keys (for
   example Attack = Left Click + R), in the data model and the screen.
5. **Profiles** — done: Settings tab has `Active Profile` (left/right switch),
   `Profile Name` (rename to premade names or the current name), `New Profile`
   (copies the active profile to the next `Profile N` name) and `Delete
   Profile` (hidden with only one profile). Each profile has its own
   bindings.
6. **JSON settings file with live reload** — done for rebinds: the page sends
   the request, the DLL writes `keybinds.json`, reloads it and shows the new
   key. External edits to the file (outside the screen) are not watched yet.
7. **Asking for a key press when rebinding** — done: picking a row waits for
   the next key or mouse button; Backspace cancels.
8. **Reset to defaults** — done: Delete during a rebind capture resets that
   row; each group has a `Reset <group> to Defaults` row; the Settings tab has
   `Reset All to Defaults`.
9. **Per-tab colored keymap picture** — each tab shows a keyboard and mouse
   picture; every key used in the tab is colored by its action group.
10. **Keycap prompts** — draw keyboard and mouse keycaps in the game's own
    button prompts.
11. **Mouse camera, menus, map, weapon wheel and minigames** — mouse look,
    menu and map pointer control, weapon wheel and minigame input.
12. **VODKA keyboard/mouse mode conflict handling** — truekeys turns VODKA's
    own keyboard and mouse mode off; falsekeys must do the same (detect it and
    disable it so the two do not fight).
13. **Packaging and install** — simple install notes/script and releases.
