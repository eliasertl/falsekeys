# ROADMAP

Ordered future work. Items are small enough to build, test in the game and
push one at a time. Update this file when an item is done or changes.

- [x] 1. **Full Keybinds screen (tabs and groups with action rows)** — done:
      tabs Vehicles, On Foot, Menus & UI and Settings with groups and
      read-only rows like `Move Left: A`; Settings shows the profile and
      plugin version.
- [x] 2. **Action table and default bindings** — done:
      `crates/controls/src/actions.rs` has 151 truekeys actions covering every
      binding of truekeys' default `truekeys.ini` and control map (on foot,
      aiming, weapon wheel, vehicles, bicycle, boat, aircraft, parachute,
      lockpicking minigames, menus & map) plus the Settings shortcut
      `open_keybinds` (default F12) that opens the Keybinds page; the Keybinds
      page lists the same ids and groups.
- [x] 3. **Port truekeys' input handling** — done for the core action
      pipeline: keyboard and mouse reading, sending the game's own control
      actions from `keybinds.json` (GPL-3.0, credit truekeys in `NOTICE`).
      Camera, menus, map, weapon wheel and minigames stay in item
      11; actions that need weapon equip are left out and listed in the log.
- [x] 4. **Multiple keys per action** — done: an action holds several keys
      (`Attack = Left Click + R`). During capture, a new key is added and a
      key already on the action is removed; rows show `Key1 + Key2`.
      Rebinds send `add` or `remove`, the input pipeline sends every key, and
      the `open_keybinds` shortcut opens the page from any of its keys.
- [x] 5. **Profiles** — done: Settings tab has `Active Profile` (left/right
      switch), `Profile Name` (rename to premade names or the current name),
      `New Profile` (copies the active profile to the next `Profile N` name)
      and `Delete Profile` (hidden with only one profile). Each profile has its
      own bindings.
- [x] 6. **JSON settings file with live reload** — done for rebinds: the page
      sends the request, the DLL writes `keybinds.json`, reloads it and shows
      the new key. External edits to the file (outside the screen) are not
      watched yet.
- [x] 7. **Asking for a key press when rebinding** — done: picking a row waits
      for the next key or mouse button; Backspace cancels.
- [x] 8. **Reset to defaults** — done: Delete during a rebind capture resets
      that row; each group has a `Reset <group> to Defaults` row; the Settings
      tab has `Reset All to Defaults`.
- [ ] 9. **Per-tab colored keymap picture** — each tab shows a keyboard and
      mouse picture; every key used in the tab is colored by its action group.
- [ ] 10. **Keycap prompts** — draw keyboard and mouse keycaps in the game's
      own button prompts.
- [ ] 11. **Mouse camera, menus, map, weapon wheel and minigames** — mouse
      look, menu and map pointer control, weapon wheel and minigame input.
- [x] 12. **VODKA keyboard/mouse mode conflict handling** — done: falsekeys
      switches VODKA's `bindings.ini` to `Enabled = 0` (with the old value in
      a comment) and reports it in the log; the game reads it on next start.
- [ ] 13. **Packaging and install** — simple install notes/script and
      releases.
- [ ] 14. **Interactions from native keys** — the keyboard device is attached
      to the player's mapper, each action has its own key source list, the
      host stand-in pad is dropped and the interaction actions are sent
      through the game's input entry; the balcony door still does not open
      with E and the prompt no longer shows. See `MEMORY.md`, native key path.
