# MEMORY.md: running notes

What exists, decisions made, and what was tested and how. Update after every
tested piece of work.

## Decisions (repository setup)

- Repository: public `falsekeys` under `eliasertl` (GitHub), default branch
  `main`. License GPL-3.0-only (`LICENSE` is the unchanged GPL-3.0 text,
  `NOTICE` holds the truekeys and VISE credit notes).
- Layout is a Cargo workspace: `crates/runtime` builds the DLL (`falsekeys.dll`,
  package `falsekeys-runtime`, lib name `falsekeys`); `crates/controls` holds
  platform-independent logic with unit tests (`falsekeys-controls`) and is
  where input handling goes later.
- No third-party Rust crates: the JSON reader/writer in
  `crates/controls/src/json.rs` is small and local. The DLL uses Rust `std`
  for file work and raw `kernel32` FFI only for `DllMain`, `CreateThread`,
  `DisableThreadLibraryCalls` and `CloseHandle`.
- Truekeys is GPL-3.0. No truekeys code is copied yet; every file later copied
  or adapted from truekeys must keep its GPL-3.0 license header and a note.
  truekeys was only inspected for its workspace layout and freestanding style
  (`crates/runtime`, `crates/controls`, `.cargo/config.toml` with `rust-lld`).

## Paths and files

- Build output: `target/release/falsekeys.dll`.
- Plugin data folder: `%LOCALAPPDATA%\falsekeys`
  - `keybinds.json`: settings, owned by the DLL.
  - `falsekeys.log`: plugin log (startup line with version, UTC time, pid,
    data path and mailbox path; settings lines; errors).
  - `status.json`: last status written every second.
- Installed copies on the VODKA machine:
  `%LOCALAPPDATA%\VODKA\mods\falsekeys.dll` and
  `%LOCALAPPDATA%\VODKA\scripts\falsekeys.luau`.
- VISE scripts root: `%LOCALAPPDATA%\VODKA\scripts` (UI kit in `scripts\lib`).
- VISE log: `%LOCALAPPDATA%\VODKA\vise.log`.
- Game install found at `D:\Other\Grand Theft Auto VI\game`; VODKA itself is
  `C:\Users\Elias\AppData\Local\VODKA`.

## `keybinds.json` schema (version 1)

```json
{
  "version": 1,
  "activeProfile": "Profile 1",
  "mouse": {
    "sensitivity": 1,
    "aimSensitivity": 0.7,
    "verticalSensitivity": 1,
    "invertY": false,
    "menuHover": true
  },
  "profiles": {
    "Profile 1": {
      "move_left": ["A"]
    }
  }
}
```

- `version` must be `1`.
- `activeProfile` must be a non-empty string and must exist in `profiles`.
- `mouse` (optional) holds the mouse look and menu hover settings; see
  "Mouse settings and menu hover" below.
- `profiles` maps a profile name to an object that maps an action id to an
  array of key names (strings).
- The DLL creates the file with the defaults above when it is missing. When
  the file is invalid, it logs the reason, leaves the file untouched and uses
  the defaults in memory.

## Bridge DLL -> Luau UI

- Problem: the VISE Luau sandbox has no file access (`io`, `os`, `loadfile`
  are removed) and the DLL is loaded by VODKA, not by VISE, so the VISE host
  event bus is not available to it.
- Decision: use VISE's own command mailbox file,
  `%LOCALAPPDATA%\VISE\custom_menu_cmd.json`, read by
  `vise.menu.poll_cmd()`. Our script never calls `vise.menu.sync`, so VISE
  treats it as a read-only mailbox listener and returns the raw file text.
- The DLL rewrites that file every 1 second with a new `seq` and
  `"owner":"falsekeys"`, `"profile":"<active profile>"`, `"version":"0.1.0"`,
  `"pid"`, `"updated"` (Unix seconds). It also carries the usual `session`,
  `menu_id`, `item_id`, `type:"action"` fields with our own namespace so other
  readers ignore it safely.
- The Luau script (`lua/falsekeys.luau`) polls every 250 ms, accepts only
  payloads that contain `"owner":"falsekeys"`, reads `profile`, and marks the
  plugin "connected" while new payloads keep arriving. After 6 seconds without
  a new payload it shows `Plugin not running`.
- Side note: VISE core rewrites `custom_menu_cmd.json` when `vise-menu` UI
  sends a command; the DLL writes again within 1 second, and the UI keeps the
  last good status during that gap.

## VISE Keybinds page

- `lua/falsekeys.luau` (`--!strict`) requires `ui_kit`, builds one `UI.page`
  with title `Keybinds` and one tab `Bindings`, rows: `UI.info("Profile", ...)`
  (profile name or `Plugin not running`) and `UI.header("Bindings")` with no
  rows under it. `on_open` refreshes the rows; the tick refreshes them while
  the page is open when the status changes.
- Registers with `UI.register("Keybinds", page, { desc = "Keyboard and mouse
  bindings for falsekeys." })`; logs `falsekeys: Keybinds page registered`.
- VISE 0.6.2 installed in VODKA uses `UI.mods_key = "F10"` (docs on main say
  F7). On this machine F10 also opens VODKA's own in-game overlay; Esc closes
  the VODKA panel and the Mods page stays. F9 toggles VODKA's top-left
  performance overlay, which otherwise covers the top-left part of the page
  (title, tab, row label).
- No own hotkey was added; the page is opened from the shared Mods menu.

## Action table and Keybinds screen (2026-12-19)

- `crates/controls/src/actions.rs`: first action table, 68 actions (id, label,
  default keys) adapted from truekeys' default layouts (credited in NOTICE).
  Tabs and groups from ROADMAP item 1: Vehicles (General, Cars, Motorbikes,
  Aircraft, Boats), On Foot (Movement, Actions, Combat, Camera), Menus & UI
  (Navigation, Map, Weapon Wheel, Radio), Settings.
- `Settings::default()` now gives `Profile 1` the default keys of every action.
  `Settings::bindings_field()` encodes the active profile as
  `action_id=Key1|Key2;...` (table order, actions with no key left out,
  unknown profile ids appended).
- The bridge `Status` has a new `bindings` field; `status.json` and the VISE
  mailbox carry it. Both are still written every second.
- `lua/falsekeys.luau`: four tabs with group headings and read-only rows
  `Label  Key` (`Left Click + R` for several keys, `Unbound` when the action
  has no key, `-` when the plugin is not running). Settings tab shows the
  profile and `falsekeys <version>`. `on_open` rebuilds every tab (only the
  shown tab was fresh at first; the other tabs showed `-`).
- Tests: `cargo test -p falsekeys-controls` 15 passed, `cargo test -p
  falsekeys-runtime` 2 passed, release build OK.

## Rebind rows (2026-12-19)

- Reverse bridge (page -> DLL): the page cannot write files, so it saves
  `vise.storage.set("rebind", "seq|action_id|Key Name")`. VISE stores it in
  `%LOCALAPPDATA%\VODKA\scripts\.data\falsekeys.json` as
  `{"rebind":"1|move_left|J"}`. The DLL polls that file every 250 ms
  (`crates/runtime/src/bridge.rs`, `crates/controls/src/rebind.rs`). The `seq`
  number stops a command from being applied twice; at startup the DLL starts
  after the seq already in the file. On a new command the DLL sets the key on
  the active profile, writes `keybinds.json`, reads it back as the live
  settings, logs `settings: rebind <action> -> <key> ... (from screen, seq N)`
  and publishes the status at once (no 1 second wait). A failed write restores
  the previous settings and logs why.
- Lua: action rows are now `UI.action` rows (selectable, `badge` shows the
  keys). Picking a row sets pending capture, `Input.keyboard(false)` stops the
  menu reading keys, and the tab shows `Rebind <label>  Press a key, Backspace
  cancels` plus `Press a key...` on the row. Capture waits until all keys are
  let go (so the selecting Enter is not captured), then scans Windows virtual
  key codes 1..222 with `vise.input.just_pressed(vk)` every tick. Mouse buttons
  1/2/4/5/6 map to Left Click, Right Click, Middle Click, Mouse 4, Mouse 5.
  Backspace cancels; the wheel is not captured. Names use the key names in the
  table (`Left Click`, `Left Arrow`, `Num 8`, ...). Closing the page cancels.
- Tests: `cargo test -p falsekeys-controls` 21 passed, `cargo test -p
  falsekeys-runtime` 2 passed, release build OK.

## Reset to defaults (2026-12-19)

- Bridge command under a second storage key `reset`:
  `vise.storage.set("reset", "seq|action_id[,action_id...]")` or `seq|*` for
  all actions. `crates/controls/src/rebind.rs` has `parse_reset_storage`,
  `parse_reset_command` and `apply_reset` (defaults come from `actions.rs`).
  The DLL polls both keys and applies new commands in `seq` order; the page
  uses one shared counter (`rebindSeq`) and at startup takes the highest
  saved sequence of both keys.
- Screen: during capture the prompt says `Press a key, Delete resets,
  Backspace cancels`; Delete resets the pending row instead of binding it (so
  the Delete key cannot be bound this way for now). Each group ends with a
  `Reset <group> to Defaults` row (badge `Reset`); the Settings tab has a
  `Defaults` group with `Reset All to Defaults`. After any reset the list
  rebuilds and the selection returns to the first row.
- Log lines: `settings: reset move_left to defaults in 'Profile 1' (from
  screen, seq N)` and `settings: reset all to defaults ...`.
- Tests: `cargo test -p falsekeys-controls` 23 passed, `cargo test -p
  falsekeys-runtime` 2 passed, release build OK.

## Profiles (2026-12-19)

- `Settings::profile_names()` (sorted names), `switch_profile(name)` and
  `create_profile(name)` (copies the active profile, then makes the new one
  active; rejects empty names, names with `|` or `;`, and duplicates).
- Bridge command under a third storage key `profile`:
  `vise.storage.set("profile", "seq|switch|Name")` or `seq|new|Name`.
  `rebind.rs` has `parse_profile_storage`, `parse_profile_command` (with
  `ProfileAction::Switch` / `New`) and `apply_profile_command`. The DLL polls
  all three keys (`rebind`, `reset`, `profile`) and applies new commands in
  `seq` order; the page uses one counter for all three.
- `status.json` and the VISE mailbox have a new `profiles` field: all names
  joined by `|`. The page reads it into `profileNames`.
- Settings tab: `Profiles` group with `UI.choice("Active Profile", ...)`
  (left/right arrows switch profile) and `UI.action("New Profile")` with the
  next free `Profile N` name as badge. About and Defaults groups unchanged.
  Rebinds and resets touch the active profile only.
- Log lines: `settings: profile switch to 'Profile 1' in 'Profile 1' (from
  screen, seq N)` and `settings: profile new to 'Profile 2' in 'Profile 2' ...`
  (the active profile in the line is the new one).
- Tests: `cargo test -p falsekeys-controls` 25 passed, `cargo test -p
  falsekeys-runtime` 2 passed, release build OK.

## Profile delete and rename (2026-12-19)

- `Settings::delete_profile(name)` removes a profile (the last one cannot be
  deleted; deleting the active profile makes the first remaining profile
  active). `Settings::rename_profile(old, new)` renames a profile and keeps
  its bindings; the active profile name follows. Name checks (non-empty, no
  `|` or `;`) are shared in `validate_profile_name`.
- Bridge `profile` commands grow `seq|delete|Name` and `seq|rename|NewName`
  (renames the active profile). `ProfileAction` has `Delete` and `Rename`.
  Log lines: `settings: profile delete 'Profile 2' in 'Casual' ...`,
  `settings: profile rename to 'Casual' in 'Casual' ...`,
  `settings: profile new 'Profile 1' in 'Profile 1' ...`.
- Settings tab: new `Profile Name` choice row (`UI.choice`) with premade
  names `Casual`, `Street`, `Formal`, `Beach`, `Night Out`, `Sport`; if the
  active name is not in the list it is shown first. Picking another name
  sends a rename. `Delete Profile` row (badge `Delete`) appears only when
  there is more than one profile; it deletes the active profile.
- Tests: `cargo test -p falsekeys-controls` 26 passed, `cargo test -p
  falsekeys-runtime` 2 passed, release build OK.

## Full action table (2026-12-19)

- `crates/controls/src/actions.rs`: 151 actions, the full port of truekeys'
  default layouts (`config/truekeys.ini` and the states of `docs/index.html`):
  Vehicles (General 17, Cars 4, Motorbikes 1, Bicycles 4, Aircraft 11,
  Boats 6), On Foot (Movement 7, Actions 17, Combat 6, Weapons 11, Camera 4,
  Parachute 9), Menus & UI (Navigation 20, Map 9, Weapon Wheel 12, Radio 5,
  Lockpicking Minigames 8). Existing ids kept; new ids added. New defaults
  include `focus_mode` = Caps Lock + F14, `pause` = Esc + P, `menu_back` =
  Left Ctrl + Backspace + Right Click, `menu_accept` = Enter + Space,
  `look_behind` = C + Middle Click, `radio_prev`/`radio_next` = , / . + wheel,
  weapon slots 1-9, `pressure_meter` Left Alt, `foot_rest` Backspace.
- `lua/falsekeys.luau`: TABS lists the same 151 ids/labels in the same order
  and groups; `VK_NAMES` now has F13 and F14. `NOTICE` updated.
- Tests: one old assertion (`!field.contains("jump=")`) also matched
  `bike_jump=`; now it checks the exact `jump` entry. `cargo test -p
  falsekeys-controls` 27 passed, `cargo test -p falsekeys-runtime` 2 passed,
  release build OK.

## Input handling (2026-12-19)

- `crates/controls/src/keymap.rs`: lua key names (`Left Click`, `Wheel Up`,
  `Left Shift`, `Num 8`, `Left Arrow`, punctuation) to Windows virtual-key
  and mouse codes. Wheel up/down use 0x100/0x101. `game_actions.rs`: each
  falsekeys action id to the game `INPUT_*` names/values of truekeys'
  `config/truekeys.ini` (including the `@LS_*`, `@STEER_*`, `@PITCH_*`,
  `@ROLL_*` groups and the per-key `bike_lean` values). `input.rs` compiles
  the active profile to per-key bindings and notes unknown key names and
  action ids with no mapping yet. `vodka.rs`: checks and edits VODKA's
  `bindings.ini` (`Enabled = 0  # falsekeys; before: Enabled = 1`).
- `crates/runtime/src/win.rs`: raw kernel32/user32 FFI (`VirtualProtect`,
  `VirtualQuery`, `FlushInstructionCache`, `GetAsyncKeyState`,
  `GetForegroundWindow`, window subclassing for the mouse wheel,
  `GetTickCount64`).
- `game.rs`: finds the game image and checks MZ + PE time stamp `0x6af783d4`
  + `SizeOfImage` `0xb06d000`. VODKA does not map the game at its preferred
  base `0x140000000` (that address is a zeroed private mapping); it maps the
  game as a module `larp-image-<hash>.dll` at a random base (this run
  `0x7ffe96ab0000`). The module header page is `PAGE_READONLY` (0x02); the
  first scan skipped it because it only accepted protect values with the
  0xF0 bits set and logged `game image not found in this process; waiting`.
  The scan now accepts any committed readable page. The DLL thread starts
  before VODKA maps the game image, so the first check fails and the
  heartbeat finds it.
- `hooks.rs` and `input.rs`: adapted truekeys hooks (credit in `NOTICE`):
  action value rows (`ROW_READ_CURRENT 0x04db8656`, `ROW_READ_PREVIOUS
  0x0501bd26`), action value history (5 sites), pressed bit
  (`DIGITAL_PRESS 0x007ccb90`, 39 calls, hold-watch call, 2 tail jumps),
  input update call (`0x0223303a` -> `0x041cb8e0`), action row read
  (`0x04db8680`), reach stubs, and the action table check (`ACTION_HASH_TABLE
  0x06191240`, index `0x33` = `INPUT_ATTACK`). Each frame (`INPUT_UPDATE`) it
  reads the game keyboard table (`KEYBOARD_STATE 0x09ab17e8`,
  `KEYBOARD_CURRENT 0x09ab1ae8`), mouse buttons via `GetAsyncKeyState` when
  the foreground window is ours, and wheel events from the window subclass;
  then publishes the driven action states with history. `ID_<hex>` action
  names resolve by index (fixed `ID_34B` / `OPEN_WHEEL_MENU` sending, which
  was reported as not in the table before).
- `bridge.rs`: at startup turns VODKA mode off if it is on (logs that one
  restart is needed), syncs bindings with `keybinds.json` and starts input;
  retries input start every heartbeat and resyncs on live rebind/reset/
  profile commands. Unmapped actions left for later: pressure_meter,
  car_radio_menu, radio_menu_hold, weapon_slot_1..9, map_zoom_in/out,
  map_waypoint, radio_tabs (need truekeys native keys or weapon equip).
- Tests: `cargo test -p falsekeys-controls` 38 passed, `cargo test -p
  falsekeys-runtime` 4 passed, release build OK.

## Keybinds menu shortcut (2026-12-19)

- `crates/controls/src/actions.rs`: added `open_keybinds` (label `Open
  Keybinds Menu`, default `F12`) under Settings, so the table has 152 actions.
  It is a falsekeys shortcut, not a game action: `controls/input.rs` skips it
  when compiling game bindings, so the runtime log no longer lists it as
  unmapped and it sends nothing to the game.
- Existing `keybinds.json` files: `Settings::add_missing_defaults()` adds the
  defaults of actions that are not in a profile yet, keeping entries that
  exist (including empty lists). `bridge.rs` calls it after loading a valid
  file, writes `keybinds.json` when anything was added and logs `settings:
  added default keys for N new action(s) in ...`.
- `lua/falsekeys.luau`: Settings tab has a `Keybinds` group with the
  `Open Keybinds Menu` row (rebindable; Delete resets it) and `Reset Keybinds
  to Defaults`, then Profiles, About and Defaults. `build_rows` now renders
  tab groups on Settings too instead of skipping them. The tick checks the
  active profile's `open_keybinds` key with `vise.input.just_pressed` and
  calls `UI.toggle_open(page)`; while a rebind capture is pending the shortcut
  is ignored. Pressing the key opens the Keybinds page directly (without F10,
  Esc, Enter) and pressing it again closes it to gameplay.
- Tests: `cargo test -p falsekeys-controls` 39 passed, `cargo test -p
  falsekeys-runtime` 4 passed, release build OK.

## Multiple keys per action (2026-12-19)

- `crates/controls/src/rebind.rs`: `RebindOp::Add` / `Remove`; command is
  `seq|action|add|Key` or `seq|action|remove|Key` (the old 3-part
  `seq|action|key` is still read as `add`). `apply_rebind` adds a key at the
  end if it is not there yet and removes all copies on `remove`; an empty key
  list is allowed (row shows `Unbound`).
- `crates/runtime/src/bridge.rs`: logs `settings: rebind <action> add <key>`
  or `remove <key>` and resyncs input, so every key of the action is driven
  (input tests pass; log went from 145 to 146 keys / 526 to 527 targets).
- `lua/falsekeys.luau`: the page keeps the key list per action from the
  `bindings` field. During capture the prompt reads `Press a key to add or
  remove it, Delete resets, Backspace cancels`; a key already on the action
  removes it, a new key adds it. The `open_keybinds` shortcut opens the page
  from any of its keys.
- Tests: `cargo test -p falsekeys-controls` 40 passed, `cargo test -p
  falsekeys-runtime` 4 passed, release build OK.

## Native key path attempt (2026-12-19, reverted)

- Goal (truekeys' native key path): attach the game's keyboard device to the
  player's mapper, give each action its own key source list with the key as
  source, and drop VODKA's stand-in pad so E opens the balcony door. The
  implementation was tried, did not open the door, and was reverted
  (`55e19f6`). The findings below are the starting points for a new attempt.
- What works: the row pipeline sends every action value the game reads
  through the hooked readers, and walking (D) moves the player. The game's
  keyboard device is `0x09AB1BC0` (vtable `0x065F2100`), attached with
  `0x041C9310(0x054579F0(device))`; the routing is rebuilt after
  `0x01BA5250(mapper 0x0AB77B90)`. A mapping's source list sits at
  `mapping+0x10`: `{u32, u32 count at +4, entries ptr at +8}`, 12-byte entries
  `{source, 0xF000, third}`; keyboard sources are the VK code (category 0,
  e.g. E = `0x45`), controller Y = `0x300b`. Listeners (prompts) are filed by
  source; byte `0x0AB7B151` makes the game file them again while the routing
  is rebuilt. A full rebind is pending while `mapper+0x2788` is set.
- Keyboard input: the device's poll `0x05457890` compares the two keyboard
  state buffers (`0x09AB17E8` and `+0x100`, current index at `0x09AB1AE8`)
  for keys 0..0xFE and, only when they differ, calls
  `0x043A1890(device, key, down)` with `down = table[cur][key] != 0`. VODKA
  writes both buffers with the same value (also with its keyboard mode off),
  so the poll never sees a change. `0x043A1890` sends
  `{packed = key<<8 | dev, flags 7/11, zero, value 1/0}` to the mapper's
  handler `0x041C94D0(mapper, ev)`, which queues it in a ring at
  `mapper+0x26b0` (count `+0x26b8`, capacity `+0x26ba`, entries `+0x26d0`).
  Writing one keyboard state buffer so the buffers differ (or calling
  `0x043A1890` from a remote thread) delivered the key: the player left the
  lean pose. Calling `0x043A1890(device, 0x45, 1)` made the CONTEXT action's
  real row value (`state+8` rows, value at `+0x4`, previous at `+0xC`) go
  1.0 and `down = 0` returned it to 0.
- Not solved: calling `0x43A1890` from the per-frame step (after the game's
  input update) set CONTEXT to 1 for one frame, then it fell back to 0 while
  the key was still held; sending down every frame left it 0; also calling
  the game's per-action input entry `0x041CBF80` (truekeys' NATIVE block)
  kept CONTEXT at 0 and was disabled. The balcony door's prompt (`Y OPEN`)
  was only visible while the host pad fed Y; after the lists were changed it
  did not show except once, right after a poll-dispatched key event at the
  rail with the camera on the door. Mouse movement turned the camera once.
- Crash found and fixed: `game::image_size` read a cached base after VODKA
  unmapped it (crash `falsekeys.dll+0x145f8`, read at base+0x3c). `game.rs`
  now checks memory with `readable()` (VirtualQuery) before every header
  read, `find_and_store` re-verifies the base and its action table
  (`verified`) and searches again when the image moved.
- Scratch tools in `.local/`: `dis.sh` / `pe.py` (disassemble exe RVAs),
  `kbwatch.py` / `kbfast.py` (keyboard buffers), `ringwatch.py`,
  `keywatch.py`, `watchctx.py`, `callkey.py` (call a game function from a
  remote thread), `holdkey.py`, `sw.py`, `small.py`, `dump.ps1`. truekeys
  source in `.local/truekeys/` (KEYBIND block `crates/controls/src/lib.rs`
  ~1301-1600, NATIVE block ~3140-3205, `native_host.rs`,
  `docs/research/native-input-notes.md`).

## Native key path for interactions (2026-12-19)

- `crates/runtime/src/native.rs` (port of truekeys' KEYBIND block and
  `push_key`): attaches the game's keyboard device to the player's mapper
  (`0x041C9310`, re-checked each frame), gives each native action a copy of
  its source list holding spare key F21 (`0x84`, PICKUP) or F22 (`0x85`,
  ENTER, CONTEXT, CONTEXT_Y, LOOT, TALK, INTERACT_LOCKON_Y), marks the routing
  dirty (`0x01BA5250`) and pushes the key down/up edges through the game's
  input queue `0x041C94D0(mapper, {packed = key<<8 | dev, flags 7/11, 0,
  value})`. Sources in the copied list keep the original `third` field
  (`0x14bd00` Y, `0x82500` A/B, `0x14ee00` X). `LOOT` (0x257) has no mapping in
  this scheme and is skipped with a log line.
- `crates/runtime/src/input.rs`: `NATIVE_KEYS` resolves the native actions;
  each tick the active profile's values are computed as before, the native
  action ids are read for the spare keys and then removed from `values` so the
  hook row copy does not drive them (the game skips its own row update for an
  action the drive answers; that was the conflict found earlier).
- `crates/controls/src/game_actions.rs`: `interact` now also sends `ENTER`.
  `DYNAMIC_SCENARIO` (was in `interact`, truekeys F22) is removed from
  `interact` and from the native keys: on the spare key it sits beside the
  door (the rail lean) and took the player off the door prompt instead of the
  prompt answering.
- The door prompt ("Y OPEN" / "Y CLOSE"): its listener in the game's
  listener registry (`base+0x9E25800` -> `+0x140` map) is filed under the raw
  pad-Y source `0x3004` and stays there whatever the ENTER action's source
  list holds (verified with the 7 native actions on `0x85`: the map at the
  door had `3004:1` and no `0x85` entry; writing the listener-stale byte
  `0xAB7B151` from outside did not refile the map). The prompt answers the
  game's input queue event for key `0x3004` on pad device 1 (`onepush.py
  0x3004 1 1` opened the door with ENTER still on `0x85`). So while the ENTER
  action is wanted (E via `interact`, F via `enter_vehicle`), falsekeys also
  pushes that pad-Y source down/up (`PAD_Y` in `native.rs`).
- Tested in the real game (pid 21464, build with the 7 native actions +
  pad-Y): at the balcony door the "Y OPEN" prompt is visible; a 0.4 s hold of
  E opened the door (glass door slid open, prompt changed to "Y CLOSE",
  e5.jpg/e6.jpg); E again closed it (e7.jpg); E again opened it (e8.jpg).
  W walked to the door, no error lines in `falsekeys.log`. VODKA's stand-in
  pad stays as it was (not dropped).
- Not tested: F (`enter_vehicle`) at a car door, other Y prompts (vehicles,
  ATM, shops), CONTEXT/CONTEXT_Y-only interactions, `LOOT` (no mapping).

## On-foot native keys (2026-12-19)

- `NATIVE_KEYS` in `crates/runtime/src/input.rs` holds 102 actions with
  truekeys' own key codes: its `[native]` on-foot keys (Space 0x20, LCtrl 0xA2,
  Backspace 0x08, LShift 0xA0, F 0x46, Q 0x51, R 0x52, Tab 0x09, G 0x47,
  T 0x54, B 0x42, N 0x4E, Z 0x5A, C 0x43, M 0x4D, Mouse1 0x01, Mouse2 0x02),
  the spare keys F16 to F23 (0x7F to 0x86) and the extra actions of each
  on-foot pad button that falsekeys targets (truekeys' generated "foot"
  lines). Two-key combos are supported: SPECIAL_ABILITY is Caps Lock 0x14 with
  F14 0x7D (the pad's L3 + R3; first list entry key 1, rest key 2, as
  truekeys' combo rule). TOGGLE_HOLSTER is on its own spare key F24 0x87
  because falsekeys' holster key is not the wheel key. DYNAMIC_SCENARIO stays
  out (it took the player off the door prompt).
- `crates/runtime/src/native.rs`: `want` is now id -> (key, second key); the
  source lists are cached by (key, second, thirds) so a rebuilt mapping gets
  the same list back; actions with no mapping in this control scheme are
  logged as one summary line (VODKA: QUICK_THROW and VEH_PUSHBIKE_SPRINT_ALT).
- `crates/controls/src/game_actions.rs`: `interact` no longer sends ENTER
  (truekeys' E is F21 PICKUP + F22 CONTEXT...; E still holds pad Y through
  `PAD_Y_ACTIONS` = ENTER, CONTEXT, CONTEXT_Y, LOOT, TALK, INTERACT_LOCKON_Y).
  `attack` and `reload` also target the nine F23 melee actions (truekeys
  `[melee]` left click and `[foot]` R). `next_camera` and `zoom_in` also
  target ACCURATE_AIM (truekeys `[aim]` V / WheelUp).
- Deviations: there are no weapon / aim layers yet, so F23 fires on every
  left click (truekeys: unarmed only, a gun only shoots) and V sends
  NEXT_CAMERA + ACCURATE_AIM. QUICK_THROW and VEH_PUSHBIKE_SPRINT_ALT have no
  mapping in this scheme (skipped, one log line). The weapon wheel and the
  radar holds in truekeys also need its hidden mappings in other input
  contexts (the LB mapping that keeps the wheel open, the radar / phone-hold
  mappings; truekeys' `srclookup` hook); those are not ported.
- Tested in the real game (pid 25972, build with 102 native actions): log
  `input: native keys for 102 on-foot action(s)`, `native: 102 action(s)
  bound to keys` (change 2), 101 bound again after game rebuilds; 2 actions
  have no mapping. E still opens and closes the balcony door (Y prompt, pad-Y
  source). Space jumps (mid-air screenshot); left click swings the arm; C
  look behind swings the camera to the front; N opens the phone (stays up
  until its exit); M opens the pause menu on the map tab; Esc closes it;
  Backspace (rest) walks the player to the rail and leans.
- Row reads (`.local/actval.py` on the game's action state) show value 1
  while the key is pushed for JUMP, NEXT_CAMERA, CONTEXT, ATTACK, AIM, SPRINT,
  RELOAD, COVER, ENTER, QUICK_SWAP_WEAPON, LOOK_BEHIND, DETONATE, PING,
  OPEN_PHOTO_MODE, DROP_WEAPON, SWITCH_SHOULDER, SNIPER_ZOOM_IN_SECONDARY,
  PICKUP and DYNAMIC_REST_SCENARIO. Still row 0: OPEN_WHEEL_MENU,
  MELEE_ATTACK and the other F23 actions, ACCURATE_AIM, TOGGLE_HOLSTER and
  REVEAL_HUD. V (NEXT_CAMERA row 1) did not change the camera view in the
  test. While the phone is open the on-foot mappings are inactive (row 0);
  close it with pad B (0x3005 on pad device 1).

## Weapon wheel hold, menu / map / shop native keys (2026-12-19)

- `crates/runtime/src/hooks.rs`: ported truekeys' `srclookup.rs`. The 12 call
  sites of the input mapper's source lookup (`0x05091FF0(table, out, &key)`)
  are redirected through a naked thunk that stores the caller's r12 in
  `CALLER_R12` and passes the return address as 4th argument. `source_lookup`
  catches lookups of LB (`0x3008`) from the mapping walk's sites `0x1D688A`
  and `0x1D694B`, reads the mapping pointer from the caller's r12 slot and
  records it in a 16-slot static list; `take_caught()` drains the list. The
  hook stays installed (new hidden mappings appear while loading into the
  world and when the wheel opens). `Installed.lookup` and the log line
  `hidden mapping walk on` report it.
- `crates/runtime/src/native.rs`: `Native::catch_hidden(base)` runs each frame
  from the tick before `apply`. For each caught mapping it reads the binding
  (`m+0x18`) and the source list (`m+0x10`); LB-only lists (count <= 4) are
  rebound to the wheel key `0x09` (OPEN_WHEEL_MENU's key) with the same list
  cache and allocator as the action lists, `m+0x10` is repointed, routing is
  marked dirty (`0x01BA5250`) and the listeners are marked stale for 30
  frames. Log: `native: WHEELMAP mapping ... binding ... sources [3008]:
  rebound to key 0x9`; non-LB lists are logged once as `left alone`.
- `crates/runtime/src/input.rs`: `NATIVE_KEYS` grew from 102 to 224 actions:
  truekeys' `[native]` menu block (manual lines W/S/A/D for the menu left
  stick, Esc pause, Space accept, LCtrl back, F13 LB, E RB, R X, Delete; and
  the generated `[menu]` lines: arrows, Y, PageUp/PageDown, C, V, M, E, R,
  F13, Space, LCtrl, Esc) plus the generated `[wheel]` lines (Q/E, F, Mouse1,
  R, LCtrl, Mouse2, Up, LShift, Left, Right, Down, C, Tab). One key per
  action, no action twice. Log now `input: native keys for 224 action(s)`; all
  224 names resolve in this build's table.
- Tested in the real game (pid 18364, log shows `hidden mapping walk on`,
  `input: native keys for 224 action(s)`, 38 `WHEELMAP ... rebound to key
  0x9` lines, no errors):
  - Wheel: holding Tab keeps the weapon wheel open (screenshot at ~1 s into
    the hold shows the full wheel); releasing Tab closes it.
  - Pause menu: Esc opens the list (Map, Game, Store, Help, Photo Studio,
    Settings); W/S move the selection; Enter accepts (opened the Game page,
    dismissed the Store's NO NETWORK dialog, answered YES on the Photo Studio
    exit prompt); Esc closes; Left Ctrl backs out (Photo Studio exit prompt);
    Q/E switch tabs (Photo Studio CAMERA / EFFECTS; Settings CONTROL SCHEME /
    CONTROLLER). Photo Studio and Settings use the D-pad actions: Down moved
    Speed -> Grid, Right switched Grid to On. The pause list itself only
    moves on the stick actions (W/S); the D-pad FRONTEND_DOWN reads row 1 but
    does not move the list (truekeys maps it the same way).
  - Map: M opens it; Q/E switch tabs (MAP / BRIEF); V toggles 2D / 3D view;
    arrows move the legend / blip focus (Down changed the legend category,
    Right focused a story blip and panned the map to it); Enter set a
    destination (prompt changed to REMOVE DESTINATION); R added a marker pin
    next to the player; Esc closes.
  - Phone: N opens it, Left Ctrl closes it.
  - On foot still works: Space jumps, left click, and the earlier keys
    (shared keys gained extra actions only in menu contexts).
  - Not tested: a shop (not visited), PageUp/PageDown, Y extra option,
    Delete, R option in a regular list, wheel item navigation (Q/E inside the
    wheel did not visibly change the hovered slot) and phone list navigation.
  - Left open: the other hidden mappings of truekeys' srclookup (radar hold,
    phone hold, focus combo L3+R3, radio menu, keypad) stay unported; only LB
    is watched and rebound.

## State-gated native keys, Shift fix and aim layer (2026-12-19)

- Bug: holding Left Shift turned the camera around. falsekeys' `wheel_stats`
  row (default Left Shift) targeted three game actions, because truekeys'
  `[wheel]` block has both `LShift = HUD_QUICK_SELECT_TOGGLE_STATS` and
  `C = HUD_QUICK_SELECT_AUDIO_PLAY_PAUSE HUD_QUICK_SELECT_TOGGLE_STATS_ALT`.
  The two C actions (native key 0x43 = C = LOOK_BEHIND) were merged into
  `wheel_stats`, so every Shift hold pushed C natively and the camera looked
  behind.
- Other duplicate effects came from the flat profile: native keys were pushed
  in every state. Enter jumped (menu_accept -> Space 0x20), Backspace and Right
  Click crouched (menu_back -> LCtrl 0xA2), Middle Click reloaded (map_marker
  -> R 0x52), Wheel Up scoped (menu_scroll_up -> Up 0x26), Wheel Down dropped
  the weapon (menu_scroll_down -> Down 0x28).
- Fix in `crates/controls/src/game_actions.rs`: `wheel_stats` targets only
  `HUD_QUICK_SELECT_TOGGLE_STATS`; the C key still presses the other two via
  `look_behind` / `map_recenter` (0x43).
- Fix in `crates/runtime/src/input.rs`: `NATIVE_KEYS` (224) is split into
  `NATIVE_FOOT_KEYS` (102), `NATIVE_MENU_KEYS` and `NATIVE_WHEEL_KEYS`; each
  native action stores a context (FOOT / MENU / WHEEL). `native_allowed` gates
  the pushes: FOOT in gameplay, MENU while the game is in a menu (the player
  no longer holds the gameplay pad: `LOCAL_PLAYER` 0x0AB5_6E38 +
  `GAMEPLAY_PAD_OF_PED` 0x0507_18B0, compared with `PAD_ONE`), WHEEL while the
  `weapon_wheel` binding is down. `FRONTEND_PAUSE` and `FEED_MESSAGE_START`
  (CTX_ANY) work in every state. Logs `input: state menu` / `input: state
  gameplay` on change.
- Phone: the phone opens on foot while the player keeps the gameplay pad, so
  its menu keys would be gated out. Ported truekeys' `phone_hud.rs` visible
  check (`HUD_MANAGER` 0x0999_ABD8, cellphone component 0xC44A_10D7,
  `STANDARD_STATE` 0x04DF_8430) with `game::readable` guards; while it is
  visible the MENU context is allowed beside gameplay. Logs `input: phone
  open` / `input: phone closed`.
- Aim layer: `SWITCH_SHOULDER` has `CTX_AIM` and `TOGGLE_HOLSTER` has
  `CTX_NO_AIM`; aiming is true while the binding with action id `aim` is
  down. X now switches the shoulder only while aiming (truekeys' `[aim]` X)
  and holsters otherwise (truekeys' `[foot]` tap:Tab); the Keybinds row label
  is now "Switch Shoulder (Aim)" (`actions.rs` and `lua/falsekeys.luau`).
- `native.rs::apply` takes the 3-tuple `(key, second, ctx)`; `CompiledBinding`
  keeps `action_id` for the wheel and aim checks. Unit tests: 40 controls, 6
  runtime (`native_keys_belong_to_one_context`,
  `native_keys_follow_the_game_state`).
- Tested in the real game (two runs: pid 7096 and pid 7812, final build pid
  7812):
  - Before the fix: holding Left Shift turned the camera 180 degrees (player
    seen from the front). After the fix in both runs: the view stays the same
    while Shift is held (day-time Shores screenshots `.local/r2_pre.jpg` /
    `.local/r2_shift.jpg`); row read during the hold: `SPRINT row0=1`,
    `LOOK_BEHIND row0=0`, `HUD_QUICK_SELECT_TOGGLE_STATS` 0.
  - Row reads during holds on foot: Enter -> `JUMP 0`, `FRONTEND_ACCEPT 0`,
    `GAME_MENU_ACCEPT 0`; Backspace -> `DUCK 0`, `CONTEXT_ACTION 0`,
    `FRONTEND_CANCEL 0`, `DYNAMIC_REST_SCENARIO 1` (rest still works);
    Wheel Down -> `DROP_WEAPON 0`, `FRONTEND_DOWN 0`, `AUDIO_DOWN 0`; Wheel
    Up -> `PHONE_RESPOND 0`, `TOGGLE_WEAPON_SCOPE 0`, `FRONTEND_UP 0`,
    `TOGGLE_FLASHLIGHT 0`; Middle Click -> `LOOK_BEHIND 1`, `RELOAD 0`,
    `FRONTEND_X 0`; C -> `LOOK_BEHIND 1`.
  - Menus: Esc opened the pause menu (`input: state menu`), S moved the
    selection to Game, Enter opened the Game submenu (Save Game selected), Esc
    closed it back to gameplay (`input: state gameplay`). M opened the map, E
    switched MAP -> BRIEF and back, Left Ctrl closed the map. (Left Ctrl and
    Backspace did not close the pause root; Esc does. Map back works.)
  - Phone: N opened it (`input: phone open`, photo of the phone UI), Left Ctrl
    closed it (`input: phone closed`); phone opened/closed again in the second
    run. At the start of the second run the phone HUD was visible for about a
    minute (`input: phone open` right after gameplay, closed when Enter /
    Backspace were pressed the first time).
  - Wheel: Tab hold kept the wheel open with and without Shift held; releasing
    Tab closed it.
  - Aim layer: X alone -> `SWITCH_SHOULDER row0=0` (was 1 before); Right Click
    + X -> `SWITCH_SHOULDER row0=1`, `AIM row0=1`.
  - Log has `input: native keys for 224 action(s)`, the state/phone
    transition lines and no errors or panics.
  - Not tested: a real shop or in-car shop (not visited), whether X switches
    shoulder with a firearm drawn while aiming (row 1 seen; no weapon in hand
    in this save), TOGGLE_HOLSTER with a weapon drawn, and phone list
    navigation (no visible selection highlight in the phone screenshot).

## Map wheel zoom (2026-12-19)

- New `crates/runtime/src/map.rs`, a zoom-only port of truekeys' `worldmap.rs`
  (GPL-3.0): hooks the map update's `call` to the camera getter
  (`CAMERA_CALL` 0x0232_2EC3 -> `CAMERA_GET` 0x0232_4020) through a naked stub
  (`camera_stub`, notes the handler in rsi) into `camera_fetched`. It calls the
  getter, records the time a drawn map camera was seen (`SEEN_MS`), and when
  zoom notches are queued applies them through the map's own zoom function
  `ZOOM_ABOUT` 0x022D_AF20 (eased per frame: `NOTCH_LN` 1.25 per notch,
  `ZOOM_EASE_MS` 60 ms, about the screen's centre), then `AFTER_MOVE`
  0x022C_9BE0, the manager's idle reset `IDLE_RESET` 0x022D_DFC0 (manager at
  `MANAGER` 0x074F_C260) and the handler's moved flag `MARK_MOVED`
  0x0232_4120. In an interior's view (`+0x3CC`) queued zoom is dropped (the
  wheel-down leave-interior step of truekeys is not ported). `PROLOGUES`
  checks the first bytes of the four called functions; a mismatching build
  logs `map: map functions do not match the supported build; wheel zoom is
  off` and leaves the map alone. `set_base` is called from `hooks::install`.
- `hooks.rs`: new `CallSite` for the map camera call; `Installed.map` logs
  `map camera on` in the hooks line.
- `input.rs`: `on_map` state = `menu && map::open(now, 300)` (camera seen in
  the last 300 ms). On the map, wheel notches go to `map::zoom` instead of
  being turned into WHEEL_UP/WHEEL_DOWN key presses (truekeys' `[map]` clears
  WheelUp/WheelDown), so they do not also push FRONTEND_UP/DOWN in menus.
  Opening the map drops the pending wheel queue; closing clears the zoom
  (`map::clear`). Logs `input: map open` / `input: map closed`.
- Unit tests: runtime now 8 (map `zoom_step` ease and `exp` factors ported
  from truekeys).
- Tested in the real game (pid 34532, log has `map camera on`, no errors):
  M opened the map (`input: map open`); 3 wheel-up notches zoomed in (view
  went from the whole Shore Dr / Ocean Beach overview to a closer street
  view; `.local/map_before.jpg` -> `.local/map_in2.jpg`); 5 wheel-down
  notches zoomed out past the opening view (islands Casanova / Starfish /
  Ocean Beach visible, `.local/map_out.jpg`); Esc closed the map
  (`input: map closed`, `input: state gameplay`); re-opening and 4 notches
  up zoomed in again (`.local/map_reopen.jpg`). No legend / tab change from
  the wheel.
- Not tested: interior map views (leave-interior on wheel down not ported),
  the map's mouse cursor/drag pan/keyboard pan, shops, in-car map; only
  scroll in/out on the world map was checked.

## World map mouse and keyboard controls (2026-12-20)

- `crates/runtime/src/map.rs` is now the full map portion of truekeys'
  `worldmap.rs` (GPL-3.0, credited in NOTICE): `PROLOGUES` checks all 10 map
  functions, the map open hook (camera call) applies queued pan
  (`world_delta` + `ADD_TARGET`), drag (`SCREEN_TO_MAP` from/to, `DRAG_INVERT`
  off), zoom about the cursor, the mouse cursor (`CURSOR_SETUP`, `CURSOR_SHOWN`,
  `SET_CURSOR`, camera `+0x48B = 2`), and interior leave on wheel down
  (`LEAVE_INTERIOR`, skipped while manager `+0x486` holds it). A second call
  site (`CENTRE_CALL 0x0232_3392` -> `SET_CURSOR 0x0232_46D0`) is redirected
  to `centre_cursor`, so the map update stops forcing the pad's centred
  cursor once the mouse moved. `keyboard_pan_step` (300 px/s, ramps from a
  quarter over 150 ms, no diagonal bonus) and `sin_cos` are ported from
  truekeys.
- `crates/runtime/src/win.rs`: `GetClientRect`, `ClientToScreen`,
  `GetCursorPos` (plus `Rect`, `Point`). `input.rs` reads the Windows cursor
  in the game window's client area each tick, calls `map::cursor_to` on
  movement, and uses the left button: movement over 30 px while held starts a
  drag (logs `input: map drag` and drags the map); release without drag is a
  120 ms tap of the `menu_accept` game action ids (sets destination / removes
  it). On the map, left-click bindings and the pan keys' bindings are skipped
  so they do not also fire attack or menu stick actions.
- Pan keys are the active profile's `move_forward`, `move_backward`,
  `move_left`, `move_right` keys (stock W/S/A/D), as truekeys uses the
  on-foot walk keys; a key hold pans with the keyboard ramp and does not move
  the menu selection. Wheel notches go to `map::zoom` (negative notches set
  the interior back-out).
- Tests: `cargo test -p falsekeys-controls` 40 passed, `cargo test -p
  falsekeys-runtime` 12 passed (4 new map tests: pan ramp, north-up move,
  heading turn, sin/cos), release build OK.
- Tested in the real game (pid 2872, log has `map camera on`, no map error):
  M opened the map (`input: map open`); moving the Windows cursor moved the
  map's cursor circle to the same spot; dragging 2400,700 -> 1400,700 logged
  `input: map drag` and panned the map with the cursor; W held 0.5 s and 0.2 s
  panned north and S 0.2 s panned back to the same view (C recentered first);
  a 0.15 s left click at 1000,800 set a Destination waypoint and changed the
  hint to `REMOVE DESTINATION`; 3 wheel notches up zoomed in about the
  cursor; Esc/M not tested after; no errors in `falsekeys.log`.
- Not tested: interior map views (wheel-down leave-interior not seen; no
  interior visited), the map's heading rotation during pan beyond north-up,
  a click on a blip (destination was set on open map ground), high-resolution
  wheel fractions, and the mouse cursor when VODKA pins or hides the Windows
  cursor (only the Windows cursor path is implemented; no raw-mouse fallback
  yet). Open map cursor over the VODKA overlay was not checked.

## Mouse look and cursor lock (2026-12-20)

- `crates/runtime/src/camera.rs` is the native mouse look and cursor lock
  from truekeys' `camera.rs` and `confine.rs` (GPL-3.0, credited in NOTICE).
  Two call sites of the look function (`LOOK_PULL 0x00E4_E3D0` at
  `0x0322_0CD3` and `0x0420_A142`) are redirected through `look_pull`, which
  calls the stock function and adds the mouse counts since the last block into
  the camera's look block (`+0x00` heading, `+0x04` pitch), scaled by the
  block's zoom factors (`+0x30` / `+0x34`), plus the look markers
  (`+0x8C`, `+0x90`, `+0x94`). Fixed stock values for now: `RADIANS_PER_COUNT`
  0.0007, aim sensitivity 0.7 (when the `aim` binding is held), no invert, no
  vehicle/aim zoom scaling. Counts older than 250 ms are dropped; two blocks
  in one frame share the latched delta.
- Raw mouse input: a dedicated `HWND_MESSAGE` thread registers
  `RIDEV_INPUTSINK` for the mouse and drains `WM_INPUT` with
  `GetRawInputData` into an atomic `(dx, dy)` pair (relative counts only).
  The game window subclass handles `WM_INPUT` as a fallback. `win.rs` gained
  the window, raw input, clip and cursor functions plus `WndClassExW`,
  `RawInputDevice` and `Msg`.
- Cursor lock: in gameplay the cursor is hidden (`ShowCursor(FALSE)` and
  `SetCursor(NULL)` on the window thread) and pinned to the game window's
  centre with a 1x1 `ClipCursor` rectangle; in menus and on the map it is
  shown again as the arrow and clipped to the client area. The per-frame step
  (`camera::sync_cursor`) posts `WM_APP + 0x174B` to the window thread when
  the mode changes or every 250 ms; focus loss releases the cursor and clip.
- `input.rs` starts the raw-input thread once the game window has focus and
  calls `camera::set_native(focused && !menu && !wheel_open, aiming)` each
  frame; when off it drains the counts. `hooks.rs` installs the look hook and
  the startup line now ends `mouse look on/OFF`.
- Tests: `cargo test -p falsekeys-controls` 40 passed, `cargo test -p
  falsekeys-runtime` 14 passed (new: atomic pair, latched blend delta),
  release build OK.
- Tested in the real game (pid 32232, `hooks: ... mouse look on`, `camera: raw
  mouse input on`, no error lines): cursor pinned at centre 1720,720 in play;
  relative mouse moves (+700, then 0,-350, then -600 after closing the map)
  turned the camera horizontally and vertically (`.local/camG.jpg`,
  `.local/camH.jpg`, `.local/camK.jpg`); M opened the map, the cursor moved
  freely to 900,500 and 2300,1000 and the map pointer followed
  (`.local/camJ.jpg`); Esc closed the map and the cursor returned to the
  centre; Esc opened the pause menu with a free cursor (1200,600) and the
  second Esc closed it and re-pinned the cursor. Not seen: mouse look while
  sitting in the beach rest pose (synthetic relative moves did not turn the
  camera there; a W tap stood the player and look worked), aim sensitivity
  with the right button, vehicles, the weapon wheel and a settings UI for
  sensitivity.

## Mouse settings and menu hover (2026-12-20)

- `keybinds.json` has an optional `mouse` object (schema stays version 1;
  old files get the defaults): `sensitivity` 1.0, `aimSensitivity` 0.7,
  `verticalSensitivity` 1.0, `invertY` false, `menuHover` true; the three
  numbers must be 0.05 to 10. `MouseSettings` in
  `crates/controls/src/settings.rs` parses/writes it, makes the flat status
  field `sensitivity=1;aimSensitivity=0.7;verticalSensitivity=1;invertY=0;menuHover=1`
  and applies `seq|field|value` commands. `rebind.rs` has `parse_mouse_storage`
  / `parse_mouse_command` / `apply_mouse_command` (storage key `mouse`);
  `bridge.rs` applies it once per new `seq`, writes and reloads
  `keybinds.json`, logs `settings: mouse <field> = <value>`; `status.rs`
  carries `mouse` in `status.json` and the VISE mailbox.
- `lua/falsekeys.luau`: Settings tab has a `Mouse` group built from the UI
  kit's own widgets: `UI.slider` rows `Sensitivity`, `Aim Sensitivity` and
  `Vertical Sensitivity` (min 0.05, max 10, step 0.05, `format = "%g"`) and
  `UI.toggle` switches `Invert Y` and `Menu Hover`. `set_mouse` updates the
  local `mouse` field after a successful send, so the status echo matches and
  the row list is not rebuilt (the highlight stays on the row). They write
  `vise.storage.set("mouse", "seq|field|value")`.
- `camera.rs` takes the settings through `camera::set_mouse`: look scale
  `0.0007 * sensitivity`, aiming multiplies by `aim_sensitivity`, pitch
  multiplies by `vertical_sensitivity`, `invert_y` flips the pitch sign.
  `input.rs` calls it from `recompile`.
- `crates/runtime/src/menu.rs` is the menu hover from truekeys' `menu.rs`
  (GPL-3.0, credited in NOTICE; focus dumps and the picker / ATM / shop
  helpers are left out). `hooks.rs` redirects the two UI frame call sites
  (`0x00CA_B155`, `0x022B_32D9` -> `0x00CA_B350`) through `ui_frame` and
  points the UI message vtable slot `0x0619_E1A0` (stock handler
  `0x0583_F9B0`) at `ui_message`; the prologues and the stock slot value are
  checked first. Reads go through `ReadProcessMemory` (`win.rs`), so bad
  pointers cannot fault. The startup line now ends `menu hover on/OFF`.
- `input.rs`: `menu_here = menuHover && menu && !on_map && focused &&
  menu::installed()`. While a menu is up the Windows cursor in the client
  area is given to `menu::set_pointer`; a left click over a focusable item
  pushes the native accept key (Space, like truekeys' `Mouse1 = key:Space`
  in menus) and is blocked over empty space. On the in-game Settings screen
  the arrows / sliders / scrollbar take the button (`on_control`) and each
  step becomes the menu's native right / left key press: D / A (0x44 / 0x41),
  because the Settings rows change with the stick-right / stick-left actions
  and not with the Right / Left arrow key actions (0x27 / 0x25); `take_lr`,
  90 ms hold / 55 ms gap. A wheel notch calls `menu::wheel_moved()` so the
  hover leaves the selection alone until the pointer moves.
- Tests: `cargo test -p falsekeys-controls` 44 passed, `cargo test -p
  falsekeys-runtime` 16 passed, release build OK.
- Tested in the real game (pid 30872, then pid 7200/after restart,
  `hooks: ... menu hover on`, no error lines): Keybinds Settings tab showed
  the Mouse group (`.local/r2.jpg`); Sensitivity `1.25` (`settings: mouse
  sensitivity = 1.25`, `.local/v5.jpg`), Invert Y `On` (`mouse invertY = 1`,
  `.local/v6.jpg`), Menu Hover Off then On (`menuHover = 0` then `1`), then
  Sensitivity back to `1` and Invert Y Off; `keybinds.json` and `status.json`
  matched each step. Pause menu: the highlight followed the pointer from Map
  to Settings (`.local/m2.jpg`), a click opened Settings (`.local/m3.jpg`),
  hover moved the highlight to Game (`.local/m8.jpg`) and a click opened the
  Game menu (`.local/m9.jpg`). With `menuHover = false`, opening the pause
  menu and moving the pointer from Map to Game left the highlight on Map
  (`.local/w3.jpg`, log had `input: state menu` without `menu: hover on`);
  hover was switched back on afterwards. In-game Settings: clicking the `>`
  arrow on the Control Scheme row changed Classic 2 / 3 to Left-Handed 3 / 3
  (`.local/u4.jpg`) and clicking `<` changed it back to Classic 2 / 3
  (`.local/u5.jpg`). Relative mouse moves with sensitivity 1.25 and Invert Y
  on still turned the camera (`.local/c1.jpg`, `.local/c2.jpg`); settings
  were restored to defaults afterwards (`.local/final2.jpg`). Not verified:
  aim sensitivity while aiming and a slider drag in the in-game Settings
  (the bare slider bar of the Controller tab was not hit by the click test);
  physical Backspace / Left Ctrl did not leave the pause root or the Game
  submenu (Right Click did, `.local/g5.jpg`; Backspace did leave the Settings
  sub-screen, `.local/t4.jpg`), and it was not determined whether that is
  existing key-path behaviour or new.
- Later the Mouse group was rebuilt with the UI kit's native widgets instead
  of action badges: `UI.slider` for the three sensitivity rows and `UI.toggle`
  for Invert Y and Menu Hover. Tested in the real game (pid 13680,
  `.local/x3.jpg` page with sliders and switches): Right on Sensitivity
  changed it `1` -> `1.05` (log `settings: mouse sensitivity = 1.05`, seq
  113, `.local/x5.jpg` with the highlight still on the row), Left changed it
  back to `1`; Enter on Menu Hover switched it Off (log `menuHover = 0`, seq
  115, `.local/x6.jpg`) and Enter again switched it On (seq 116, `.local/x7.jpg`).
  A mouse drag on the slider bar did nothing: VISE pages take keyboard /
  gamepad input, so sliders change with Left / Right and switches with Enter.

## World FPS drop from per-frame VirtualQuery (2026-12-20)

- Report: in the world the game fell from 20 FPS (VODKA's frame cap) to
  10-13 FPS (70-90 ms frames, CPU and GPU under 50 %) since native keys.
- Diagnosis (temporary timing in the per-frame step, now removed): in menus
  and loading the tick took 0.1 ms, in the world 64 ms average (max 84 ms),
  and 63.7 ms of that was `phone_open` alone. The native key part took
  0.06 ms, the binding scan 0.02-0.1 ms, and the hook call counts were small
  (about 210 row reads, 6 pressed-bit calls, 7 source lookups and 1 look
  call per frame). `phone_open` and `in_menu` read game memory through
  `game::readable`, which calls `VirtualQuery` for every field. In the world
  those `VirtualQuery` calls took about 3 ms each (63.7 ms per frame for the
  phone check), while `ReadProcessMemory` takes 25-36 us; the likely cause is
  waiting on the process address-space lock the streaming threads use, but
  that was not proven. falsekeys used almost no CPU; the game's main thread
  only waited.
- Fix (`crates/runtime/src/game.rs`, `input.rs`, `menu.rs`): new
  `game::read_bytes<N>` using `ReadProcessMemory` on the current process
  (fault-free, no `VirtualQuery`), used by `phone_open` (all r8/r16/r32/r64
  helpers), `in_menu` (player pointer) and the menu hover's `read<const N>`.
  `game::readable` stays for startup checks (`start`, `map::set_base`,
  `find_and_store`) and has a note not to use it per frame.
- Tested in the real game (VODKA 0.8.1, game pid 25968): with the old build
  in the world 12.2-12.5 FPS, tick avg 63.8 ms, phone avg 63.7 ms; with the
  fix 20.0 FPS (VODKA's cap, window title `20 fps 50.0 ms/frame`), VODKA
  overlay 60 FPS with 20 real FPS (3x DLSS frame generation), tick 0.27 ms
  including the phone check (25-35 us). Phone still detected: N opened it
  (`input: phone open`, `.local/final2.jpg`, 60 FPS / 20 real FPS with the
  phone UI), Left Ctrl closed it (`input: phone closed`); `.local/final1.jpg`
  shows the world at 60 FPS / 20 real FPS. Tests: 44 controls + 16 runtime
  pass, release build OK.

## Weapon wheel and minigame mouse pointer (2026-12-20)

- `crates/runtime/src/hooks.rs`: ported truekeys' right-stick pad writer hook
  (`RIGHT_STICK_CALL 0x007A_4689` -> `WRITE_RIGHT_STICK 0x020C_D2B0`,
  `set_right_stick`), the game frame counter (bumped in the input update
  hook) and the lockpick minigame detection (row reads of the 8
  `LOCKPICK_*` / `LOCKPICK_SINGLE_STICK_*` / `SNAPGUN_*` states stamp
  `MINIGAME_FRAME`; a stamp within 6 frames means a minigame is open).
  The startup hooks line now ends `right stick on/OFF`.
- `crates/runtime/src/camera.rs`: `take_counts()` drains the raw mouse counts
  for the wheel pointer and minigames instead of the camera.
- `crates/runtime/src/input.rs`: while the weapon wheel key is held, the
  mouse counts move a pointer inside the stick circle (0.004 x mouse
  sensitivity per count, clamped to 1.0); past length 0.3 it drives
  `HUD_QUICK_SELECT_RIGHT_AXIS_X/_Y` and `RADIAL_MENU_NAV_LR/_UD` as values
  and overrides the pad right stick. While a lockpick minigame is open, the
  mouse is the right stick: the pointer drives `LOCKPICK_RIGHT_LR/_UD`,
  `LOCKPICK_SINGLE_STICK_LR/_UD` and `SNAPGUN_LR/_UD`; WASD still drives the
  left stick. Native mouse look is off in both states. Logs
  `input: weapon wheel open (mouse moves the pointer)` / `closed` and
  `input: minigame open (mouse moves the right stick)` / `closed`.
- Tests: `cargo test -p falsekeys-controls` 40 passed, `cargo test -p
  falsekeys-runtime` 16 passed, release build OK.
- Tested in the real game (pid 29756, `hooks: ... right stick on`, no error
  lines): Tab held opened the weapon wheel; relative mouse moves moved the
  highlight from Unarmed to the Convict Kalinga .50 (`.local/w3a.jpg` ->
  `.local/w3b.jpg`), a left click equipped it and the HUD showed the pistol
  with 7 / 49 ammo after releasing Tab (`.local/w4b.jpg`). Not tested: a real
  lockpick minigame (slim jim / key copying / hotwire / snap gun; no minigame
  was reached in this run, so the minigame mouse path is built but not seen
  in game).

## NPC reply prompts (Greet E / Taunt F) and keycap prompts (2026-12-20)

- Keys: `crates/controls/src/actions.rs` default `greet` = E and
  `interact_negative` = F. `crates/controls/src/game_actions.rs`: `interact`
  (E) also targets `INTERACT_LOCKON_POS` and `INTERACT_POS`; `enter_vehicle`
  (F) also targets `INTERACT_LOCKON_NEG` and `INTERACT_NEG`.
- `crates/runtime/src/input.rs` `NATIVE_FOOT_KEYS`: the four reply actions are
  native keys on key E (`0x45`) and F (`0x46`), so the game's own mapping holds
  them and right click on a person shows Greet on E and Taunt on F.
- Keycap prompts (`crates/runtime/src/glyphs.rs`, part of truekeys'
  `glyphs.rs`): the game has no icon for an action bound to a keyboard key, so
  falsekeys embeds truekeys' icon library
  (`crates/runtime/assets/input_icons_truekeys.gfx`, built by truekeys'
  `tools/build_icon_library.py` from CC0 Kenney "Input Prompts" pictures and
  its keycap glyphs) and answers the UI's `input_icons.gfx` lookup with it
  (memory: path). The token resolver (`0x145B6C900`, both calls), the icon
  source vtable slot (`0x1462F3370`) and the hint update
  (`0x140591980`) get the keycap for `INTERACT_LOCKON_POS` / `INTERACT_POS`
  (keycap 1004, E) and `INTERACT_LOCKON_NEG` / `INTERACT_NEG` (keycap 1005,
  F), by token name or hash. A hint with one of these tokens and no icons is
  marked for rebuild (`0x14076C100`: 0x400, then 0x200) at most once a second.
  Startup hooks line ends `keycap prompts on/OFF`; log lines
  `keycaps: input_icons.gfx answered with the keycap library` and
  `keycaps: hint ... has no icons; marked for rebuild`.
- Fix (2026-12-20): E also triggered the middle finger while locked on. The
  interact key carries `TALK` and `INTERACT_LOCKON_Y` on F22 and falsekeys
  also held the raw pad-Y source (`PAD_Y_ACTIONS`). While aiming (right mouse
  held: lock-on), those two actions are now not sent and the raw pad-Y source
  is not held; doors (not aiming) still answer E through pad-Y.
- Tests: `cargo test -p falsekeys-controls` 44 passed, `cargo test -p
  falsekeys-runtime` 16 passed, release build OK; installed and started
  (pid 38848 then new run): hooks line `... right stick on, keycap prompts on`,
  log `keycaps: input_icons.gfx answered with the keycap library`.
- Real game: the user tested the NPC interaction and saw Greet on E and Taunt
  on F; the fix for the middle finger on E was built and installed after that
  test and is not yet confirmed in the game.

## Test log

### 2026-12-20: NPC replies and keycap prompts

- Built, 44 controls + 16 runtime tests pass; installed DLL. Log: `hooks: ...
  keycap prompts on`, `keycaps: input_icons.gfx answered with the keycap
  library`. User tested right click at an NPC: Greet shows the E keycap and
  Taunt the F keycap (user report). Then the middle finger that E also
  triggered was fixed (aiming guard in `input.rs`) and the DLL was rebuilt,
  installed and the game restarted (hooks on, gameplay reached, `.local/r1.jpg`).
  The middle finger fix itself was not re-tested in game.

### 2026-12-20: weapon wheel and minigame mouse pointer

- Built release, 40 controls + 16 runtime tests pass; installed DLL and Lua;
  started VODKA 0.8.1 launcher, game pid 29756. `falsekeys.log`: `hooks: ...
  menu hover on, right stick on`; `input: weapon wheel open (mouse moves the
  pointer)` / `closed`; `input: minigame ...` did not appear (no minigame
  reached). Screenshots `.local/w2.jpg` (wheel open), `.local/w3a.jpg` /
  `.local/w3b.jpg` (highlight moved from Unarmed to Convict Kalinga .50 by
  mouse), `.local/w4a.jpg` (click on the wheel) and `.local/w4b.jpg` (pistol
  equipped in the world). Minigame mouse not tested in game.

### 2026-12-20: shared read helper (audit follow-up)

- Moved the fault-free read into `game::read_bytes<N>` (used by `input.rs`
  and `menu.rs`), added the per-frame warning on `game::readable`, and
  reworded the cause as unproven. 44 controls + 16 runtime tests pass,
  release build OK. Real game (pid 36108): `20 fps 50.0 ms/frame` in the
  world (`.local/z8.jpg`, 60 FPS / 20 real FPS with 3x frame generation);
  N opens the phone (`.local/z2.jpg`), Left Ctrl closes it; Esc pause menu
  opens, the pointer moved the highlight from Map to Settings
  (`.local/z7.jpg`), Esc back to gameplay; no error lines in
  `falsekeys.log`.

### 2026-12-20: world FPS fix (VirtualQuery in phone check)

- Built release, 44 controls + 16 runtime tests pass; installed DLL. VODKA
  0.8.1 launcher Play at desktop 2468,1358; account picker with
  `.local/holdkey.py 0.4 enter`; window `Americas | VODKA 20 fps 50.0
  ms/frame`.
- Before fix (pid 38556): in the world 12.2-12.5 FPS, tick 63.8 ms of which
  `phone_open` 63.7 ms. After fix (pid 25968): 20.0 FPS cap restored
  (`final1.jpg`, overlay 60 FPS / 20 real FPS with 3x frame generation);
  N opens the phone (`final2.jpg`), Left Ctrl closes it; no error lines in
  `falsekeys.log`.

### 2026-12-20: mouse settings and menu hover

- Built release, 44 controls + 15 runtime tests pass; installed DLL and Lua;
  started VODKA 0.8.1 launcher, game pid 30872. Log: `hooks: action values on,
  pressed bit on, input update on, hidden mapping walk on, map camera on,
  mouse look on, menu hover on`, `menu: hover on/off`, `settings: mouse ...`.
- Screenshots: `.local/r2.jpg` (Mouse group in the Keybinds Settings tab),
  `.local/v5.jpg` (Sensitivity 1.25), `.local/v6.jpg` (Invert Y focused),
  `.local/v8.jpg` (after Menu Hover off), `.local/m2.jpg` (Settings hovered),
  `.local/m3.jpg` (Settings opened by click), `.local/m8.jpg` (Game hovered),
  `.local/m9.jpg` (Game menu opened by click), `.local/c1.jpg` /
  `.local/c2.jpg` (camera after vertical moves with sensitivity 1.25 / invert
  on), `.local/final.jpg` (back in gameplay with default mouse settings).
- Second run after the audit fixes (game pid 7200): Settings arrow click test
  `.local/u3.jpg` (Classic 2 / 3 before), `.local/u4.jpg` (Left-Handed 3 / 3
  after the `>` click), `.local/u5.jpg` (Classic 2 / 3 after the `<` click);
  Menu Hover off test `.local/w1.jpg` (Keybinds page), `.local/w3.jpg` (pause
  menu with Map still highlighted after moving the pointer to Game); then
  Menu Hover back on and `.local/final2.jpg` (gameplay, defaults restored).
- Native widget run (game pid 13680): `.local/x3.jpg` (Settings tab with
  `UI.slider` rows and `UI.toggle` switches), `.local/x5.jpg` (Sensitivity
  1.05, row still highlighted), `.local/x6.jpg` (Menu Hover Off),
  `.local/x7.jpg` (Menu Hover On); `keybinds.json` and `vise.log`
  (`falsekeys: mouse ...`) matched each step. Values are back at defaults.

### 2026-12-20: mouse look and cursor lock

- Built release, 40 controls + 14 runtime tests pass; installed DLL; started
  VODKA 0.8.1 launcher, game pid 32232. `falsekeys.log`: `hooks: ... mouse
  look on`, `camera: raw mouse input on`, `input: state gameplay`, `input: map
  open`, `input: map closed`, no errors.
- `.local/movemouse.py DX DY [steps] [sleep]` sends relative `mouse_event`
  counts (needed because `sw.py move` / pyautogui `moveTo` uses `SetCursorPos`,
  which cannot move a cursor clipped to the 1x1 pin).
- Screenshots: `.local/camF.jpg` (stood up after W), `.local/camG.jpg` (after
  +700 counts), `.local/camH.jpg` (after 0,-350 counts), `.local/camI.jpg`
  (map open with cursor at 900,500), `.local/camJ.jpg` (map cursor at
  2300,1000), `.local/camK.jpg` (after -600 counts in play), `.local/camL.jpg`
  (pause menu with free cursor).

### 2026-12-20: world map mouse and keyboard controls

- Built release, 40 controls + 12 runtime tests pass; installed DLL; started
  VODKA 0.8.1 launcher, game pid 2872. `falsekeys.log`:
  `hooks: ... map camera on`, `input: map open`, `input: map drag`, no map
  errors. Screenshots `.local/m1.jpg` (map open), `.local/m2.jpg` (cursor at
  2400,700), `.local/m3.jpg` (drag pan), `.local/m5.jpg` (C recenter),
  `.local/m6.jpg` (W pan), `.local/m8.jpg` (S pan back), `.local/m13.jpg`
  (click destination), `.local/m14.jpg` (wheel zoom in).

### 2026-12-19: map wheel zoom

- Built release, 40 controls + 8 runtime tests pass; installed DLL; started
  VODKA 0.8.1 launcher via posted window clicks (the cursor was clipped to
  another monitor in this session), game pid 34532. `falsekeys.log`:
  `hooks: ... map camera on`, `input: map open`, `input: map closed`, no
  errors.
- M opened the map; 3 wheel-up notches zoomed in, 5 wheel-down notches zoomed
  out (islands visible), Esc closed the map back to gameplay, re-opening and 4
  notches up zoomed in again. Screenshots `.local/map_before.jpg`,
  `.local/map_in2.jpg`, `.local/map_out.jpg`, `.local/map_closed.jpg`,
  `.local/map_reopen.jpg`.

### 2026-12-19: Shift camera fix, state-gated native keys, aim layer

- Built release, 40 controls + 6 runtime tests pass; installed DLL and script;
  restarted VODKA 0.8.1; game pid 7096 (first build) and 7812 (final build).
- First build (pid 7096): before fix Shift turned the camera to the player's
  face; with the fix Shift held keeps the same view, `SPRINT row0=1`,
  `LOOK_BEHIND row0=0`; Enter/Backspace/Wheel/Middle Click row reads show no
  leaked actions (details in the section above). Pause, map, phone (N,
  Left Ctrl), wheel (Tab, Tab+Shift) worked; state/phone logs correct.
- Final build (pid 7812): aim layer added. X alone `SWITCH_SHOULDER row0=0`,
  Right Click + X `SWITCH_SHOULDER row0=1`; Shift hold screenshots
  `.local/r2_pre.jpg` / `.local/r2_shift.jpg` show the same view;
  Enter/Backspace after phone closed: `JUMP 0`, `DUCK 0`; N / Left Ctrl phone
  open/closed logs; no errors in `falsekeys.log`.

### 2026-12-19: multiple keys per action

- Installed DLL + script, restarted the game from VODKA 0.8.1 launcher (game
  pid 20108). `falsekeys.log` startup, hooks and `input: controls started` OK;
  `vise.log` no errors from the script; F12 opened the Keybinds page.
- Vehicles tab, `Exit Vehicle  F`: Enter (`multi_capture.jpg`) showed the new
  prompt; `R` gave `Exit Vehicle  F + R` (`multi_add.jpg`), log
  `settings: rebind veh_exit add R in 'Profile 1' (from screen, seq 29)`,
  `keybinds.json` `"veh_exit": ["F", "R"]`, input log 146 keys / 527 targets.
- Enter then `F` removed it: row `R` (`multi_remove.jpg`), log `rebind veh_exit
  remove F ... seq 30`, `["R"]`. Enter then `R` gave `Unbound`
  (`multi_unbound.jpg`, seq 31); Enter then Delete reset the row to `F`
  (`multi_final.jpg`, log `reset veh_exit to defaults ... seq 32`).
- Not tested: pressing two keys at once in game for one action (input pipeline
  tests and the log count cover the bindings), adding a mouse button to a row
  with the new command, and the `open_keybinds` shortcut with several keys.

### 2026-12-19: Keybinds menu shortcut

- Restarted the game from VODKA with the new DLL and script (pid 31240).
  `falsekeys.log`: `settings: added default keys for 1 new action(s) in
  C:\Users\Elias\AppData\Local\falsekeys\keybinds.json`; `keybinds.json` now
  has `"open_keybinds": ["F12"]`; the unmapped-actions log line still lists
  only the 17 old actions (no `open_keybinds`); `input: controls started`.
  `vise.log` has `falsekeys: Keybinds page registered`.
- In gameplay, F12 opened the Keybinds page directly (`f12_open.png`,
  `f12_open.jpg`). E switched tabs to On Foot and Settings; Settings showed
  `KEYBINDS`, `Open Keybinds Menu  F12`, `Reset Keybinds to Defaults  Reset`,
  then Profiles and About (`f12_settings.jpg`). F12 closed the page to
  gameplay (`f12_closed.jpg`) and reopened it on Settings (`f12_reopen.jpg`).
- Rebound `Open Keybinds Menu` with Enter -> F11: capture showed `Rebind Open
  Keybind...` and `Press a key...` (`f12_capture.jpg`), log
  `settings: rebind open_keybinds -> F11 in 'Profile 1' (from screen, seq 27)`,
  row showed `F11` (`f12_rebound.jpg`). F12 then did nothing; F11 closed
  (`f11_closed.jpg`) and reopened (`f11_reopen.jpg`). Enter -> Delete reset
  it: log `settings: reset open_keybinds to defaults ... seq 28`,
  `keybinds.json` back to `F12`, row showed `F12` (`f12_reset.jpg`), and F12
  closed (`f12_final_closed.jpg`) and reopened the page (`f12_final_open.jpg`).
- Not tested: the shortcut while the plugin is not running, and multiple
  keys for `open_keybinds` (the page still binds one key).

### 2026-12-19: input handling

- First run with the new DLL: `falsekeys.log` showed `vodka: its own keyboard
  mode was on; switched off in D:\Other\Grand Theft Auto VI\game\bindings.ini
  (Enabled = 0): restart the game once for it to apply`, then
  `input: game image not found in this process; waiting` (header page was
  PAGE_READONLY, see above). External inspection of the process modules
  showed the game as `larp-image-b99f876b74d4a77f.dll` at `0x7ffe96ab0000`
  with MZ, stamp `0x6af783d4`, size `0xb06d000` and the action hash table at
  `base+0x06191240` (`index 0x33` = `0x07ce1e61`).
- After the scan fix and a restart: log showed `vodka: its own keyboard mode is
  off (D:\Other\Grand Theft Auto VI\game\bindings.ini)` (bindings.ini stays
  `Enabled = 0`), hook lines for out-of-reach stubs, `hooks: action values on,
  pressed bit on, input update on (base 0x7ffe96ab0000)`, `input: profile
  'Profile 1' -> 145 key(s), 525 game action target(s)`, `input: controls
  started (858 keys in the action table)`, later `input: mouse wheel listener
  installed on the game window`. VODKA mode off means menu mouse clicks no
  longer pass; Enter at the Account Picker with `.local/holdkey.py 0.35 enter`
  reached gameplay. `vise.log` still has `falsekeys: Keybinds page
  registered`; no errors.
- In gameplay: holding W for 1.5 s moved the player forward to the wall
  (`before_w.jpg`, `after_w.jpg`); holding D for 1.2 s strafed right along
  the counter (`before_d.jpg`, `after_d.jpg`); holding Left Click brought up
  the fists/combat stance (`punch1.jpg`, `punch2.jpg`). Right Click did not
  show a clear aim change unarmed. Not tested: vehicles, weapons, wheel,
  rebinding while input runs, mouse wheel effect in game.
- Final build with `ID_34B` resolve fix (`runtime` 4 tests passed): log has no
  `ID_34B`/not-in-table warning and reports 526 game action targets; VODKA
  mode still off. After loading, W moved the player to the balcony door
  (`fw_before.jpg`, `fw_after_w.jpg`) and Left Click raised the fist
  (`fw_after_click.jpg`).


### 2026-12-19: full action table

- Installed DLL + script, moved the old `keybinds.json` to
  `keybinds.json.before-full-table`, started the game from the VODKA launcher
  (pid 7304). `falsekeys.log`: `settings: created ... keybinds.json with
  defaults`; `vise.log`: `falsekeys: Keybinds page registered`, no errors;
  `keybinds.json` holds all 151 actions with defaults.
- Vehicles tab 1/49 with General rows (`p1_small.jpg`); scrolled to Aircraft:
  `Select Target Left Num 7`, `Select Target Right Num 9`, `Vertical Flight
  Mode E` (`p9_small.jpg`). On Foot 1/60, scrolled: `Reset Actions to
  Defaults` (`p6_small.jpg`), Combat with `Focus Mode Caps Lock + F14`,
  `Switch Shoulder X`, `Greet / Positive Reply G`, `Dress / Taunt H`
  (`p7_small.jpg`), Weapons 1-9 and `Previous Weapon Wheel Up`
  (`p8_small.jpg`). Settings (`p2_small.jpg`) and Menus & UI 1/59 Navigation
  with `Navigate Up/Down/Left/Right` (`p3_small.jpg`).
- Backspace twice closed the page to gameplay (`final_small.jpg`).
- Not tested: scrolling to the Bicycles, Parachute, Map, Weapon Wheel, Radio
  and Lockpicking groups in the game (unit tests and the id/label check cover
  them); wheel keys cannot be bound on the page (known, the wheel is not
  captured).

### 2026-12-19: profile delete and rename

- Installed DLL + script, restarted the game from VODKA 0.8.1 launcher (game
  pid 27160, then pid 3908 after the log wording change). `vise.log`
  `falsekeys: Keybinds page registered`, no errors.
- Settings tab with two profiles showed `Active Profile  Profile 1  1 / 2`,
  `Profile Name  Profile 1  1 / 7`, `New Profile  Profile 3` and `Delete
  Profile  Delete` (`del_settings2_small.jpg`).
- Rename: Right arrow on `Profile Name` renamed Profile 1 to `Casual`; log
  `settings: profile rename to 'Casual' in 'Casual' (from screen, seq 22)`,
  `keybinds.json` `activeProfile: Casual` with `Casual` and `Profile 2`,
  `status.json` `"profiles":"Casual|Profile 2"`; the page showed `Profile
  Name  Casual  1 / 6` (`renamed2_small.jpg`).
- Delete: switched to Profile 2 with Right on `Active Profile` (seq 23), then
  Enter on `Delete Profile`: log `settings: profile delete 'Profile 2' in
  'Casual' (from screen, seq 24)`, active fell back to `Casual`, `keybinds.json`
  kept only `Casual`, `status.json` `"profiles":"Casual"`; the page showed
  `Casual  1 / 1` and the `Delete Profile` row was gone (`deleted_small.jpg`).
- Re-tested after the log wording change: `New Profile` (seq 25) and `Delete
  Profile` (seq 26) logs read `profile new 'Profile 1'` and `profile delete
  'Profile 1'`; back to one profile (`finalprof_small.jpg`). Backspace twice
  closed the page to gameplay (`profiles_delete_final_small.jpg`).
- Input notes: a 0.3 s held arrow key sometimes moved two rows in the page;
  a 0.15 s hold (`py -3 .local/holdkey.py 0.15 down`) moved one row. After a
  force-closed game the VODKA 0.8.1 launcher needs the crash banner closed and
  Play pressed again before the game starts.
- Not tested: switching with Right/Enter on `Active Profile` (Right was used
  to switch in the game), rename back to a `Profile N` name, the Settings
  rows with the plugin not running.

### 2026-12-19: profiles

- Installed DLL + script, restarted the game from VODKA 0.8.1 launcher (game
  pid 18300). `vise.log` `falsekeys: Keybinds page registered`, no errors;
  `status.json` carried `"profiles":"Profile 1"`.
- Settings tab showed `Active Profile  Profile 1  1 / 1` with arrows, `New
  Profile  Profile 2` (`profsettings2_small.jpg`). Enter on `New Profile`:
  log `settings: profile new to 'Profile 2' in 'Profile 2' (from screen, seq
  13)`, `keybinds.json` had `activeProfile: Profile 2` and both profiles,
  storage `{"profile":"13|new|Profile 2",...}`, Settings showed `Profile 2
  2 / 2` and `New Profile  Profile 3` (`newprofile_small.jpg`).
- In Profile 2, rebound `Move Right` to `J` (seq 14): On Foot showed `Move
  Right  J` (`p2rebind_small.jpg`); `keybinds.json` had Profile 1
  `move_right: D` and Profile 2 `move_right: J`.
- Settings, Left arrow on `Active Profile`: log `settings: profile switch to
  'Profile 1' in 'Profile 1' (from screen, seq 15)`, Settings showed
  `Profile 1  1 / 2` (`after_switch_small.jpg`), `activeProfile` Profile 1.
  On Foot in Profile 1 showed `Move Right  D` (`p1_view_small.jpg`).
- Backspace twice closed the page to gameplay (`profiles_final_small.jpg`).
- Not tested: switching with Right arrow/Enter, Reset All on a second profile
  (unit test covers it), the Settings rows with the plugin not running.
- Game navigation note: a held Tab press sometimes did not change the tab;
  verify the tab in a screenshot before sending keys.

### 2026-12-19: reset to defaults (VODKA 0.8.1)

- Installed DLL + script, started the game from VODKA 0.8.1 launcher (Play at
  desktop 2468,1207; game pid 4056). `falsekeys.log` startup line OK;
  `vise.log` `falsekeys: Keybinds page registered`, no errors.
- Settings tab showed `Profile 1`, `falsekeys 0.1.0`, `Defaults` with `Reset
  All to Defaults  Reset` (`open1_small.jpg`). On Foot tab showed `Reset
  Movement to Defaults` as the last Movement row, 1/26 (`onfoot2_small.jpg`).
- Row: picked `Move Left`, prompt `Rebind Move Left  Press a key, Delete
  resets, Backspace cancels` (`prompt_small.jpg`); `J` saved `rebind
  7|move_left|J`; picking it again and pressing Delete reset it to `A`
  (`resetrow_small.jpg`), storage `{"rebind":"7|move_left|J","reset":
  "8|move_left"}`, log `settings: reset move_left to defaults ... seq 8`.
- Group: set `Move Forward` to `K` (seq 10), picked `Reset Movement to
  Defaults` (row 8): all seven Movement rows back to defaults
  (`group_before_small.jpg`, `group_after_small.jpg`), log `settings: reset
  move_forward,move_backward,move_left,move_right,sprint,jump,crouch to
  defaults ... seq 11`.
- All: `next_camera` was `J` from a stray rebind (seq 9); `Reset All to
  Defaults` on the Settings tab restored `next_camera` to `V` (`keybinds.json`),
  log `settings: reset all to defaults in 'Profile 1' ... seq 12`.
- Closed with Backspace twice; final screenshot in gameplay
  (`final_small.jpg`). Not tested: the `Plugin not running` view of the new
  reset rows, and scrolling to reset rows of the long tabs.
- VODKA 0.8.1: the launcher showed an exit-code banner after the old game
  was force-closed with taskkill; Play still worked.

### 2026-12-19: editable rows and live rebind

- Installed the new DLL and script, restarted the game through VODKA
  (pid 9564). Opened Keybinds (F10, Esc, Enter, F9). On Foot tab, picked
  `Move Left   A` (Enter): tab showed `Rebind Move Left  Press a key, Backspace
  cancels` and the row `Press a key...` (`r6_small.jpg`). Pressed J: row showed
  `J` (`r7_small.jpg`), storage file `{"rebind":"1|move_left|J"}`,
  `keybinds.json` had `"move_left": ["J"]`, log `settings: rebind move_left ->
  J in 'Profile 1' (from screen, seq 1)`.
- Right Click captured as `Right Click` (seq 2); Space captured as `Space`
  (seq 3) without activating the row again (the kit input is off during
  capture). Backspace on `Move Right` cancelled: page stayed open, row stayed
  `D`, storage seq unchanged (`r10_small.jpg`). Move Left set back to `A`
  (seq 4, `r11_small.jpg`); Backspace twice closed the page to gameplay
  (`r12_small.jpg`). `vise.log` shows `falsekeys: rebind ...` lines, no errors.
- Left Click and the wheel were not tried. The mouse button names were tested
  with Right Click only.

### 2026-12-19: action table and full Keybinds screen

- Installed the new DLL and script, moved the old `keybinds.json` to
  `keybinds.json.before-actions`, started the game from VODKA launcher
  (pid 17572). `falsekeys.log`: `settings: created ... keybinds.json with
  defaults`. `vise.log`: `falsekeys: Keybinds page registered`, no errors.
- Opened with F10 (VODKA panel) -> Esc -> Enter -> F9 to hide the perf overlay.
  Saw: title `KEYBINDS`, tabs `VEHICLES | ON FOOT | MENUS & UI | SETTINGS`,
  `GENERAL` with `Exit Vehicle F`, `Accelerate W`, ..., `Headlights H`
  (`step10_small.jpg`).
- First opening showed `-` on the non-Vehicles tabs (stale rows built before
  the first payload). Fixed `on_open` to rebuild all tabs and hot-reloaded the
  script (`falsekeys: Keybinds page registered` again).
- Re-opened and checked all tabs: Vehicles (General keys shown), On Foot
  (Movement: W, S, A, D, Left Shift, Space, Left Ctrl), Menus & UI (Navigation:
  arrows, Enter, Left Ctrl, Esc), Settings (Profile 1, falsekeys 0.1.0)
  (`step13_small.jpg`, `step15_small.jpg`, `step18_small.jpg`). Tab key
  switches tabs; Backspace twice closes to gameplay (`step19_small.jpg`).
- Key taps from `sw.py key` were often missed by the game; a 0.25-0.3 s held
  key through `.local/holdkey.py` worked every time. Recorded in
  `AGENTS.local.md`.
- Not tested: scroll position inside long groups, and the `Plugin not running`
  rows of the new screen (the skeleton's message was tested on 2026-12-18).

### 2026-12-18: setup, skeleton build, first game test

- `cargo build --release -p falsekeys-runtime`: OK, 12.5 s, `falsekeys.dll`
  214 KB.
- `cargo test -p falsekeys-controls`: 10 passed. `cargo test -p
  falsekeys-runtime`: 2 passed.
- Load test without the game (Python `ctypes.WinDLL`): DLL loaded, background
  thread wrote `falsekeys.log`, created `keybinds.json`, wrote `status.json`
  and `C:\Users\Elias\AppData\Local\VISE\custom_menu_cmd.json`.
- Game test through VODKA launcher (VODKA 0.7.7, VISE 0.6.2, game window
  `Americas`, process `vodka.exe`):
  - Starting the game needed a click on VODKA's Play button and a click in the
    game window to pass the "Account Picker" screen, then about 4 minutes of
    loading before VISE started scripts.
  - `falsekeys.log` has the startup line with pid 34544 at 2026-12-18T20:49:55Z.
  - `vise.log` has `falsekeys: Keybinds page registered`, `ui_kit: drawing with
    game (game sprites)`, `ui_kit: text and buttons now in the game's own font
    and icons`; no `ui_kit: ... failed` errors.
  - Keyboard test: F10 opened the Mods page (and VODKA's F10 overlay); Esc
    closed the VODKA overlay; Enter opened Keybinds; F9 hid VODKA's perf
    overlay. Screenshot `shot-20261218-220019-417-monall.png` shows the page:
    title `KEYBINDS`, tab `BINDINGS`, row `Profile  Profile 1` (from the
    bridge), heading `BINDINGS`, empty content area, `BACK B` hint.
  - Backspace went back to the Mods list (`shot-20261218-220035-861-monall.png`)
    and a second Backspace closed it to gameplay
    (`shot-20261218-220042-818-monall.png`).
- VODKA 0.7.7 opens its own F10 overlay together with the VISE Mods page;
  Esc closes the VODKA panel and the Mods page stays. F9 hides VODKA's
  top-left performance overlay, which covers the page title/tab/row label.
- Second game run without the DLL (DLL moved out of `mods`, game pid 23244):
  `vise.log` again has `falsekeys: Keybinds page registered`; the page opened
  with F10, Esc, Enter and showed `Plugin not running` in the Profile row
  (`shot-20261218-220409-969-monall.png`). Backspace returned to the Mods list
  and a second Backspace closed it to gameplay
  (`shot-20261218-220429-958-monall.png`). No new lines were added to
  `falsekeys.log` during this run, as expected. The DLL was moved back to
  `mods\falsekeys.dll` afterwards.
- Not tested: mouse input inside the VISE page (ui_kit menus are driven by
  keyboard or gamepad per its Controls table, so there is no mouse navigation
  in the kit to test).
- Local tooling notes: `sw.py --scale` fails with a PIL error on this
  machine, so screenshots were taken at scale 1 and resized with PIL; the
  cursor was clipped to the left monitor until `ClipCursor(NULL)` was called.
  Both are written down in `AGENTS.local.md`.
