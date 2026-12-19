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
      Camera, menus/native keys, map, weapon wheel and minigames stay in item
      11; actions that need the native key path or weapon equip are left out
      and listed in the log.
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
- [x] 14. **Native key path for interactions and on-foot keys** — done:
      `native.rs` attaches the game's keyboard device, gives each native
      action a source list holding its key and queues the key edges in the
      game's input queue. First the interaction actions on F21 / F22: E
      opens and closes the balcony door; the door prompts listen on the pad-Y
      source itself, so the Y actions hold that source too while wanted. Then
      the rest of truekeys' `[native]` on-foot actions (102 actions: Space,
      F, Mouse1, ..., the spare keys F16 to F24, the focus-mode two-key combo
      and the extra actions of each on-foot pad button falsekeys targets).
      Then truekeys' hidden LB mappings (the `srclookup` walk hook, WHEELMAP):
      the weapon wheel now stays open while Tab is held. Also truekeys'
      `[native]` menu, map, shop and wheel-page actions (NATIVE_KEYS now 224:
      W/S/A/D stick nav, arrows, Space accept, LCtrl back, Esc, Q/E tabs,
      Y, PageUp/PageDown, C, V, M, R, F13, Delete and the wheel keys).
      Tested: jump, punch swing, look behind, phone, map, rest, door; pause
      menu navigation, accept, back, tabs, Photo Studio and Settings (arrows,
      sliders); map tabs, 2D/3D view, blip focus, set destination, add marker;
      wheel held open and closing on release; row 1 for 20+ actions. Open: the
      radar / phone hold, focus combo, radio menu and keypad hidden mappings
      of `srclookup` (only LB is watched); MELEE_ATTACK (F23), ACCURATE_AIM,
      TOGGLE_HOLSTER and NEXT_CAMERA still need a check; a real shop was not
      visited. See `MEMORY.md`, native key path for interactions, on-foot
      native keys, weapon wheel hold and menu / map / shop native keys.
