# AGENTS.md: how to work on falsekeys

This file is the guide for every agent that works on falsekeys. Read it
completely before the first change.

- `AGENTS.md` (this file): the workflow, the build and generic install/test
  steps, and the screen-watch guide for seeing the Windows desktop. It is
  generic and committed.
- `AGENTS.local.md`: machine-specific paths (VODKA and game folders, VISE
  folders, the screen-watch helper) and the local test steps. It is
  git-ignored and never committed. Copy `AGENTS.local.example.md` to
  `AGENTS.local.md` on a new machine and fill in the values.
- `MEMORY.md`: running notes of what exists, the decisions made, and what was
  tested and how.
- `ROADMAP.md`: ordered future work.
- `NOTICE`: license and credits (truekeys, VISE). falsekeys is GPL-3.0-only.

## What this project is

falsekeys is an alternative to truekeys (https://github.com/FiveNine/truekeys)
for running the console build of GTA VI 1.0.2.1 on PC, tested first on the
**VODKA** launcher (https://github.com/skuza-oss/vodka).

- A native Rust DLL, loaded by VODKA from its `mods` folder, handles keyboard
  and mouse input and the game's control actions (core action pipeline in
  place; camera, menus, map, wheel and minigames come later).
- A VISE Luau script (https://github.com/letilav0/VISE, required) draws the
  **Keybinds** page inside VISE's shared **Mods** menu with VISE's UI kit
  (`scripts/lib/ui_kit.luau`).
- Settings live in one JSON file, `keybinds.json`, owned by the DLL. There is
  no INI parser.

## Repository layout

| Path | Contents |
| --- | --- |
| `Cargo.toml` | Rust workspace (`crates/controls`, `crates/runtime`). |
| `crates/runtime` | The DLL (`falsekeys.dll`, crate `falsekeys-runtime`). On load it starts a background thread, writes its log, reads/creates `keybinds.json`, serves the status bridge, turns VODKA's keyboard mode off, finds the game image and hooks its action rows and input update to send game actions. |
| `crates/controls` | Platform-independent logic with unit tests: JSON reader/writer, `keybinds.json` settings, bridge payloads, action-to-game-action mapping, key name mapping, VODKA `bindings.ini` handling. |
| `lua/falsekeys.luau` | The VISE Luau script: registers the `Keybinds` page in the Mods menu. Requires VISE's `ui_kit` library. |
| `NOTICE`, `LICENSE` | GPL-3.0-only license and the truekeys/VISE credit notes. |

### Paths and the bridge (record changes in `MEMORY.md`)

- Plugin data folder: `%LOCALAPPDATA%\falsekeys`
  - `keybinds.json`: settings, schema version 1.
  - `falsekeys.log`: plugin log (startup line, settings, errors).
  - `status.json`: last status written by the DLL (running, version, profile,
    bindings, pid, updated, seq).
- Bridge: VISE's Luau sandbox has no file access. The DLL writes its status
  JSON every second to VISE's command mailbox,
  `%LOCALAPPDATA%\VISE\custom_menu_cmd.json`, with `"owner":"falsekeys"` and a
  new `seq`. The Luau script polls `vise.menu.poll_cmd()` (read-only client;
  it never calls `vise.menu.sync`) and accepts only payloads with the owner
  marker. It shows the profile from the payload; after 6 seconds without a new
  payload it shows `Plugin not running`. The page opens and works when the DLL
  is not running.
- VISE's UI kit is required and is **not** copied into this repository. Install
  VISE with its `scripts/lib/ui_kit*.luau` and `ui_kit_atlas.png`.

### `keybinds.json` schema (version 1)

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

- `version`: must be `1`.
- `activeProfile`: profile name; must exist in `profiles`.
- `mouse` (optional): mouse look and menu hover settings. `sensitivity`,
  `aimSensitivity` and `verticalSensitivity` are numbers from 0.05 to 10
  (defaults 1, 0.7, 1); `invertY` and `menuHover` are true/false (defaults
  false, true). Missing fields keep their defaults, so files without `mouse`
  still work.
- `profiles`: profile name -> (action id -> array of key names).
- If the file is missing, the DLL creates it with defaults from the action
  table (`crates/controls/src/actions.rs`). If it is invalid, the DLL logs the
  reason, leaves the file untouched, and uses defaults in memory.
- Action ids and their default keys live in `crates/controls/src/actions.rs`.
  The screen layout in `lua/falsekeys.luau` lists the same ids under its tabs
  and groups; keep the two in step.
- The bridge payload also carries `bindings`, a flat string of the active
  profile: `action_id=Key1|Key2;...` (`Settings::bindings_field`). The page
  parses this to show the keys of each row. It also carries `mouse`:
  `sensitivity=1;aimSensitivity=0.7;verticalSensitivity=1;invertY=0;menuHover=1`
  (`MouseSettings::field`).
- Mouse settings flow (page -> DLL): the Settings tab has a `Mouse` group
  with `UI.slider` rows `Sensitivity`, `Aim Sensitivity` and `Vertical
  Sensitivity` (0.05 to 10, step 0.05, `%g` number) and `UI.toggle` switches
  `Invert Y` and `Menu Hover`. A change writes
  `vise.storage.set("mouse", "seq|field|value")` under the storage key
  `mouse`. The DLL polls the same file, applies a new command once, writes
  `keybinds.json`, reads it back, logs `settings: mouse <field> = <value>` and
  publishes the status at once. The camera (`camera::set_mouse`) and the menu
  hover use the new values on the next frame.
- Menu hover (`crates/runtime/src/menu.rs`, ported from truekeys): the UI
  system's message handler slot and the two UI frame call sites are hooked.
  While a menu (not the map) is up and `menuHover` is on, the menu item under
  the Windows pointer gets the focus; a left click over an item presses the
  native accept key, and on the game's Settings screen the `<` / `>` arrows,
  slider bars and scrollbar become native right / left presses (D / A keys).
  A wheel notch leaves the selection where it is until the pointer moves.
- Rebind flow (page -> DLL): pick a row, press a key. An action can hold
  several keys (`Attack = Left Click + R`). A key that is not on the action
  yet is added; a key that is already on the action is removed. The page
  writes `vise.storage.set("rebind", "seq|action_id|add|Key Name")` or
  `seq|action_id|remove|Key Name` to VISE's per-script storage file,
  `%LOCALAPPDATA%\VODKA\scripts\.data\falsekeys.json`. The DLL polls that
  file every 250 ms (`crates/controls/src/rebind.rs`), applies a command only
  when `seq` is new, writes `keybinds.json`, reads it back as the live
  settings, logs `settings: rebind <action> add <key>` or `remove <key>` and
  publishes the status at once. Backspace cancels a capture; the mouse wheel
  is not captured. Delete during a capture resets that row to its default
  keys.
- Reset flow (page -> DLL): the page writes `vise.storage.set("reset",
  "seq|action ids")` or `seq|*` for every action, under the storage key
  `reset`. The DLL polls the same file, applies the new command once, restores
  the default keys from the action table, writes `keybinds.json`, reads it
  back, logs `settings: reset ...` and publishes the status at once. Every
  group has a `Reset <group> to Defaults` row; the Settings tab has
  `Reset All to Defaults`.
- Profiles: the status payload carries `profiles`, the names of all profiles
  joined by `|` (profile names must not contain `|` or `;`). The Settings tab
  has an `Active Profile` choice row (left/right switches profile), a
  `Profile Name` choice row that renames the active profile to one of the
  premade names (`Casual`, `Street`, `Formal`, `Beach`, `Night Out`, `Sport`
  in `lua/falsekeys.luau`; the current name is shown first when it is not a
  premade name), a `New Profile` action that copies the active profile to the
  next free `Profile N` name and switches to it, and a `Delete Profile`
  action (only when more than one profile exists; deleting the active profile
  switches to the first remaining one; the last profile cannot be deleted).
  The page writes `vise.storage.set("profile", "seq|switch|Name")`,
  `seq|new|Name`, `seq|delete|Name` or `seq|rename|NewName` (renames the
  active profile) under the storage key `profile`. The DLL applies it to the active profile only,
  writes `keybinds.json`, reads it back, logs `settings: profile ...` and
  publishes the status at once. Rebinds and resets change the active profile
  only.

## Build and test commands

Run from the repository root in Git Bash on Windows:

```
cargo build --release -p falsekeys-runtime
cargo test -p falsekeys-controls
cargo test -p falsekeys-runtime
```

- Build output: `target/release/falsekeys.dll`.
- Fix every build error or failing test before installing.
- No third-party crates are used by the DLL. Do not add dependencies unless a
  feature needs them; if you add one, record why in `MEMORY.md`.

## Agent workflow (follow these steps in order)

1. **Read first.** Before any change, read `AGENTS.md`, `AGENTS.local.md` and
   `MEMORY.md`.
2. **Pick one small item.** Choose one small unfinished item from `ROADMAP.md`
   (or a clear bug or setup need). Keep it small enough to build, test and push
   in one go.
3. **Build.** Build with the exact command listed in `AGENTS.md`; fix all build
   errors first.
4. **Install locally.** Copy the DLL and the Luau script to the local
   VODKA/VISE folders named in `AGENTS.local.md`, then start or restart the
   game through VODKA.
5. **Test in the real game after every change.** Take a fresh screenshot, look
   at it, check the plugin log (`falsekeys.log`) and the VISE log
   (`vise.log`). A change is not done without a screenshot or log that shows
   it.
6. **Fix failures.** If the test fails, fix the cause and repeat steps 3–5 for
   that change.
7. **Update notes.** Update `MEMORY.md` (what changed, what was tested, the
   result) and `ROADMAP.md` (done or changed items).
8. **Commit and push.** Commit and push after each tested working piece. Do
   several small commits while working. Use the commit style below. Never use
   the words "milestone" or numbered phases in commit messages. Never commit
   `AGENTS.local.md`.
9. **Keep this file true.** When the workflow changes (new command, new folder,
   new test step), update `AGENTS.md` in the same commit so it always matches
   how the agent really works. Machine-specific details stay in
   `AGENTS.local.md`.

## Commit style

All commits follow the same simple style:

- One small, single-purpose change per commit (for example docs, then the
  Rust skeleton, then the Luau page, then the test notes). Split a larger
  change into commits like this when possible.
- One short first line that says what the change does, in the imperative and
  in English: a verb, then the subject. About 8 to 12 words. No prefix, no
  type tag, no trailing period.
- No body and no footer lines. No `Co-Authored-By` or tool attribution.
- Say the actual change in plain words. Do not use "milestone", numbered
  phases, or vague words like "update" or "fix stuff".
- Never mention or commit `AGENTS.local.md`, `.local/`, `.screen-watch/` or
  `target/`.

Examples from this repository:

```
Add repository docs, license, credits and agent guide
Add Rust DLL skeleton with settings file and status bridge
Add VISE Keybinds page reading plugin status from the bridge
Record real-game test results and overlay handling notes
```

## Generic install steps (VODKA + VISE)

1. Build: `cargo build --release -p falsekeys-runtime`.
2. Copy `target/release/falsekeys.dll` into VODKA's `mods` folder (the folder
   beside `vodka.exe`; in the launcher: **Mods > Open folder**) as
   `falsekeys.dll`.
3. Make sure VISE is installed with `vise-luau.asi` active in VODKA's
   `plugins` folder and `ui_kit*.luau` + `ui_kit_atlas.png` in
   `%LOCALAPPDATA%\VODKA\scripts\lib`.
4. Copy `lua/falsekeys.luau` into `%LOCALAPPDATA%\VODKA\scripts\` as
   `falsekeys.luau`. (VODKA's VISE script folder is `scripts` beside
   `vodka.exe`; VISE hot-reloads edits in that folder.)
5. Close the game if it runs, then start the game through VODKA (launcher or
   `vodka.exe`). The DLL loads before the game starts.
6. In the game, open the Mods menu (**F10** or **LB + RB**), pick **Keybinds**
   and check the page: title `Keybinds`, the profile line from the bridge (or
   `Plugin not running`), and the empty `Bindings` area. Close it with
   **Backspace** or **B**.
7. Check the logs:
   - `%LOCALAPPDATA%\falsekeys\falsekeys.log` has the startup line with
     version, time and data path.
   - `%LOCALAPPDATA%\falsekeys\keybinds.json` exists (created on first load).
   - `%LOCALAPPDATA%\falsekeys\status.json` and
     `%LOCALAPPDATA%\VISE\custom_menu_cmd.json` update every second.
   - `%LOCALAPPDATA%\VODKA\vise.log` shows
     `falsekeys: Keybinds page registered` and no `ui_kit: ... failed` errors.

If the page must work without the DLL, remove `falsekeys.dll` from `mods`,
restart, and check that the page still opens and shows `Plugin not running`.

## screen-watch: see the screen, act, and check

You are debugging on a real Windows desktop. Looking at the code is not enough:
bugs in apps, websites and mods show up in what is drawn on the screen and in
how the interface reacts to input. screen-watch gives you eyes (real
screenshots) and hands (real mouse and keyboard input) on the Windows computer.

The one rule behind every other rule: **claim only what you saw in a fresh
screenshot.** Code, guesses and memory of how an app usually looks are not
evidence. When you report "it works" or "the button is missing", the screenshot
you just took is the proof.

### Requirements and setup

The computer needs:

- Windows 10 or 11 with an unlocked, logged-in desktop (lock screen, UAC
  prompts and the login screen cannot be seen or controlled).
- Python 3.10 or newer.
- The Python packages `mss`, `Pillow`, `pyautogui`, `pywin32`.
- Internet access during setup only. No admin rights for normal apps.

The helper script is `sw.py` (from the private `screen-watch` skill). Its path
on this machine is in `AGENTS.local.md`. The skill folder also has
`scripts/setup.ps1`, which finds or installs Python, installs the packages and
runs the doctor check.

Before every test session, run the check once (cheap, one call):

```
py -3 "<path-to-screen-watch>\scripts\sw.py" doctor
```

`doctor` prints JSON and is ready when it shows `"ok": true`. If `doctor`
fails or `sw.py` is missing:

- Get the helper from the screen-watch skill (`scripts/sw.py`). If it is
  missing, ask the user for the skill folder; the helper is not part of this
  repository.
- Run the setup script:
  `powershell -ExecutionPolicy Bypass -File "<path-to-screen-watch>\scripts\setup.ps1"`
- Without the setup script:
  `py -3 -m pip install --user mss Pillow pyautogui pywin32`, then run
  `doctor` again.
- If `doctor` still fails, tell the user plainly that you cannot see the
  screen, and do not pretend to test anything.

In the commands below, `<sw>` means
`py -3 "<path-to-screen-watch>\scripts\sw.py"`. You can run it from any folder.
Screenshots and the action log go to `.screen-watch/` in the current folder
(git-ignored in this repository).

### The loop: see, act, verify

1. **See the starting state.** Take a screenshot and open the PNG with the
   image-reading tool. Know what is on screen before you touch anything.
2. **Find the target.** Run `windows --filter <text>` or `windows`, then
   `focus --title <text>`. Check the focus result. Act only on a window that
   is really in front.
3. **Act in small batches.** A click, a short text, a key press, a drag. Not a
   whole scripted session.
4. **Verify with a fresh screenshot.** Open the new PNG and compare what you
   see with what you expected. If it did not change as expected, do not repeat
   blindly: look, think about why (wrong window, focus stolen, wrong
   coordinates, app still loading), then adapt.
5. **Continue or stop.** When the goal is reached, stop. Two failed attempts
   with the same approach means stop, take a screenshot, explain what you see,
   and ask.

Never report an interface state you did not see after your last action. When a
fix is done, take one final screenshot and report its path.

### Looking at screenshots and coordinates

- `screenshot` returns JSON with `path`, `image_size`, `region`
  (`[left, top, width, height]` in desktop pixels), `cursor` and `foreground`.
  Open the PNG with the image-reading tool. Read the text on screen from the
  image; do not guess it.
- Convert a pixel position in the image to desktop pixels:
  `desktop_x = region[0] + pixel_x * region[2] / image_size[0]` and
  `desktop_y = region[1] + pixel_y * region[3] / image_size[1]`.
  With `--scale 1` on the primary monitor this is just `pixel_x`, `pixel_y`.
- Click the center of a target, not its edge. For small controls, take a
  `--region x,y,w,h` crop with `--scale 2` first so you can measure accurately.
- `cursor` reports the pointer position in desktop pixels. After a `move`,
  confirm the new cursor position to check your coordinates.
- Monitors left of or above the primary have negative coordinates. The helper
  is DPI aware, so 125%/150% display scaling needs no math.

### Commands

Every command prints one JSON object to stdout and logs itself to
`.screen-watch/actions.log`. Exit code 0 means success, 1 means an error (read
the `error` field), 2 means the emergency stop fired.

| Command | What it does |
| --- | --- |
| `<sw> doctor` | Checks Windows, Python, packages, displays and screen capture. |
| `<sw> screenshot [--monitor all\|N] [--region x,y,w,h] [--scale 1.0] [--out path]` | Saves a PNG, prints its path and region. |
| `<sw> windows [--filter TEXT]` | Lists visible titled windows: hwnd, title, pid, process, rect, minimized, foreground. |
| `<sw> focus (--title TEXT \| --pid N) [--wait S]` | Restores and brings a window to the front. |
| `<sw> cursor` | Pointer position, foreground window, monitor under the pointer. |
| `<sw> move X Y [--duration S]` | Moves the pointer to X,Y. |
| `<sw> click [X Y] [--button left\|right\|middle] [--double]` | Clicks X,Y (or the current pointer). |
| `<sw> drag X1 Y1 X2 Y2 [--button left] [--duration S]` | Presses, moves and releases. |
| `<sw> scroll CLICKS [--at X Y]` | Scrolls the wheel; positive is up, negative is down. |
| `<sw> key COMBO [COMBO ...] [--repeat N] [--interval S]` | Presses keys or combos, e.g. `enter`, `tab`, `ctrl+s`, `alt+f4`. |
| `<sw> type "TEXT" [--enter] [--interval S]` | Types text into the focused field. |
| `<sw> wait SECONDS` | Sleeps, then returns. Use it after actions that trigger loading. |

Notes that save time:

- `type` takes one quoted string. Wrap the text in double quotes; for text
  starting with `-`, add `--` before it. `--enter` presses Enter after typing.
- `key` accepts several combos: `<sw> key tab tab enter`. Key names: `enter`,
  `esc`, `tab`, `space`, `backspace`, `delete`, `up/down/left/right`, `home`,
  `end`, `pageup`, `pagedown`, `f1`–`f12`, `ctrl`, `alt`, `shift`, `win`, or
  single characters.
- `windows` output includes `process` (exe name). Use it to pick the right
  window when titles are similar.
- `focus` returns `"focused": true/false`. If it is false, Windows refused the
  switch: ask the user to click the window, or press `alt+tab` with `key`, then
  check again.

### Game and mod test recipes

- Read the log files first when something is wrong: `falsekeys.log` for the
  DLL and `vise.log` for VISE. They show errors the screenshot cannot show.
- Start VODKA (launcher or `vodka.exe`) from the terminal when possible so you
  can restart it cleanly. Wait through loading with `wait` and screenshots until
  the game menu is visible. Do not click during loading.
- Use `windows --filter <name>` and `focus --title <name>` in a loop with
  `wait` instead of assuming the first window is the game.
- Set the game to **Windowed** or **Borderless windowed** for reliable
  screenshots. Exclusive fullscreen with HDR often gives black screenshots and
  ignores input.
- Games read input once per frame. Give 0.1–0.3 s between actions (`wait`, or
  `--interval`). A very short key tap can be missed: hold a key for about
  0.2–0.4 s (press, sleep, release) when a tap does nothing.
- Navigate menus with keys and clicks, one step at a time, and take a
  screenshot after each step. For small menus use
  `screenshot --region x,y,w,h --scale 2` so text is readable.
- Host launchers and overlays can share the same hotkey as the Mods menu
  (F10) or cover parts of a VISE page (for example a performance panel in the
  top-left). Close or hide the host overlay, then take the screenshot.
- Large screenshots may be too big for the image reader. Resize a copy to
  JPEG or PNG under the size limit (keep the original path for the report).
- If the game screenshot is black (exclusive fullscreen, HDR, DRM/protected
  window, elevated game, locked screen): try windowed/borderless, turn HDR off,
  or run the terminal as administrator. If it is still black, stop pretending
  you can see it and say clearly what you verified instead (log lines, files
  on disk, window titles) and what you could not verify.

### Safety rules

- **Emergency stop.** Pushing the mouse into the top-left corner aborts the
  next input action (exit code 2, `failsafe` error). The user can also take
  over by moving the mouse. If the failsafe fires or the user takes over, stop
  input, screenshot, and ask how to continue.
- **Visible log.** Every command is written to `.screen-watch/actions.log` with
  its time and result. Do not hide or edit it; the user reads it to see what
  happened.
- **Ask the user first before anything with real-world effect:** deleting or
  overwriting files (including save files), payments or purchases, sending
  messages, emails, posts or form submissions to real services, installing or
  uninstalling software, changing system, display or game settings, closing
  apps with unsaved work, or accepting licence/security prompts.
- **No secrets on screen.** Never type passwords, payment details or tokens.
  If a sign-in is needed, ask the user to log in, then continue.
- **Anti-cheat games are off limits.** Never automate input in games protected
  by anti-cheat (Vanguard, Easy Anti-Cheat, BattlEye, Ricochet and similar).
  Single-player modded games without anti-cheat, such as VODKA and the game
  here, are fine. Do not click into other games.
- **Do not loop on failure.** Two failed attempts with the same approach means
  stop, screenshot, explain what you see, and ask.
- **Stay on the task.** Do not click around the desktop or use other apps
  beyond what the task needs.

### When something goes wrong

| Symptom | Likely cause and fix |
| --- | --- |
| `doctor` says packages are missing | Run the setup script, or `py -3 -m pip install --user mss Pillow pyautogui pywin32`. |
| Screenshot is black or the capture check fails | Locked screen, UAC prompt, DRM/protected window, or exclusive fullscreen with HDR. Unlock, answer the prompt by hand, or run the app windowed/borderless. |
| Click lands in the wrong place | Target app runs as administrator and the terminal does not. Re-check the coordinate math with `cursor`. |
| `focus` returns `focused: false` | Windows refused the switch, or the user is active. Ask the user to click the window, or use `key alt+tab`. |
| Typed text is incomplete | Window lost focus or app is slow. Focus, click the field, raise `--interval` to 0.05, verify with a screenshot. |
| `failsafe` error | Pointer is in the top-left corner. Move it away and retry. |

### What to report

- What you did, step by step, with the screenshot path as evidence for each
  visible result.
- What you saw versus what you expected, in plain words.
- What you could not test or verify, and why.
- Any approval you asked for and never got: the task stops there until the
  user answers.
- When a fix is done, take a final screenshot and give its path.
