# ROADMAP

Ordered future work. Items are small enough to build, test in the game and
push one at a time. Update this file when an item is done or changes.

1. **Full Keybinds screen (tabs and groups with action rows)** — the real
   screen: tabs for Vehicles (General, Cars, Motorbikes, Aircraft, Boats), On
   Foot (Movement, Actions, Combat, Camera), Menus & UI (Navigation, Map,
   Weapon Wheel, Radio) and Settings; rows like `Move Left: A`. (Skeleton page
   with title, profile line and empty area is done.)
2. **Action table and default bindings** — port truekeys' action table and
   default bindings (GPL-3.0, credit truekeys; keep license headers and notes
   on copied/adapted files).
3. **Port truekeys' input handling** — keyboard and mouse reading, sending the
   game's own control actions (GPL-3.0, credit truekeys).
4. **Multiple keys per action** — one action can hold several keys (for
   example Attack = Left Click + R), in the data model and the screen.
5. **Profiles** — Profile 1, Profile 2, and so on; each profile has its own
   bindings; the active profile is selected in the screen.
6. **JSON settings file with live reload** — screen edits go through the
   bridge to `keybinds.json`, the DLL reloads on change, and the screen shows
   the new values.
7. **Asking for a key press when rebinding** — picking a row waits for the
   next key or mouse button and stores its name.
8. **Reset to defaults** — restore the default bindings of a row, a group, or
   all bindings.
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
