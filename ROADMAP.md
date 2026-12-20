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
      own button prompts. Part done: the icon library (`glyphs.rs`, embedded
      truekeys library) and keycaps for the NPC replies (Greet E, Taunt F)
      work; the other buttons, sticks and mouse keycaps are open.
- [ ] 11. **Mouse camera, menus, map, weapon wheel and minigames** — mouse
      look, menu and map pointer control, weapon wheel and minigame input.
      World map controls are done (`map.rs`, ported from truekeys' worldmap.rs):
      the mouse moves the map's own cursor, a left drag pans (a click without
      a drag sets a destination), movement keys pan, wheel up/down zooms about
      the cursor, and wheel down leaves an interior's view. Menus and weapon
      wheel keys and the wheel hold are done. Mouse camera look is done
      (`camera.rs`, ported from truekeys' camera.rs and confine.rs): raw mouse
      input feeds the camera's own look block, the cursor is hidden and pinned
      to the window centre in gameplay and free in menus and on the map.
      Mouse settings are done: `keybinds.json` `mouse` object, Settings tab
      Mouse group (sensitivity, aim sensitivity, vertical sensitivity, invert
      Y, menu hover), status `mouse` field and `camera::set_mouse`. Menu hover
      is done (`menu.rs`, ported from truekeys' menu.rs): the item under the
      pointer gets the focus, click gating, wheel lock and the in-game
      Settings arrows / sliders / scrollbar. The weapon wheel mouse pointer
      (right stick hook) and the lockpick minigame mouse right stick are done
      (minigame path built, not yet seen in a real minigame). Open: vehicle
      sensitivity / camera auto-center, aim zoom scaling, and the radar / phone
      hold, focus combo, radio menu and keypad hidden mappings.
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
      `[native]` menu, map, shop and wheel-page actions (224 in all, split
      into NATIVE_FOOT_KEYS, NATIVE_MENU_KEYS and NATIVE_WHEEL_KEYS with a
      context per action: foot keys in gameplay, menu keys in menus and while
      the phone HUD is visible, wheel keys while the weapon wheel is held,
      pause in every state; `wheel_stats` follows truekeys and targets only
      HUD_QUICK_SELECT_TOGGLE_STATS, so Shift no longer looks behind; the X
      aim layer switches shoulders only while aiming). Tested: jump, punch
      swing, look behind, phone, map, rest, door; pause menu navigation,
      accept, back, tabs, Photo Studio and Settings (arrows, sliders); map
      tabs, 2D/3D view, blip focus, set destination, add marker; wheel held
      open and closing on release; Shift hold keeps the camera forward; Enter,
      Backspace, Middle Click and wheel up/down push no gameplay keys on foot;
      phone open (N) and close (Left Ctrl) still work with the menu keys.
      Open: the radar / phone hold, focus combo, radio menu and keypad hidden
      mappings of `srclookup` (only LB is watched); MELEE_ATTACK (F23),
      ACCURATE_AIM, TOGGLE_HOLSTER and NEXT_CAMERA still need a check; a real
      shop was not visited; phone list navigation was not seen to move. See
      `MEMORY.md`, native key path for interactions, on-foot native keys,
      weapon wheel hold and menu / map / shop native keys, state-gated native
      keys.
