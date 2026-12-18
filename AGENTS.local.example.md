# AGENTS.local.md: local-only notes (git-ignored)

Copy this file to `AGENTS.local.md` and fill in the values for your machine.
Never commit `AGENTS.local.md`.

## Paths on this machine

- VODKA folder (contains `vodka.exe` and `vodka-launcher.exe`):
- VODKA mods folder (`.dll` / `.asi` files VODKA loads before the game starts):
- Plugin data folder (default `%LOCALAPPDATA%\falsekeys`):
- VISE scripts folder (`falsekeys.luau` goes here):
- VISE lib folder (`ui_kit*.luau`, `ui_kit_atlas.png`):
- VISE log file (`vise.log`):
- Game folder (game install used by VODKA):
- screen-watch helper `sw.py`:
- screen-watch setup script `setup.ps1` (if present):
- screen-watch skill folder (if present):

## Local install steps

1. Build from the repo root in Git Bash:
   ```
   cargo build --release -p falsekeys-runtime
   ```
2. Copy the DLL:
   ```
   cp target/release/falsekeys.dll "<VODKA mods folder>/falsekeys.dll"
   ```
3. Copy the Luau script:
   ```
   cp lua/falsekeys.luau "<VISE scripts folder>/falsekeys.luau"
   ```
4. Start or restart the game through VODKA (close the game first: the DLL
   loads at game start).

## Local test steps

1. Run the screen-watch check:
   ```
   py -3 "<sw.py>" doctor
   ```
   It must print `"ok": true`.
2. Start the game through VODKA and wait for the game window:
   ```
   py -3 "<sw.py>" windows --filter <game window text>
   ```
3. Focus the game, take a screenshot and open the PNG:
   ```
   py -3 "<sw.py>" focus --title <game window text>
   py -3 "<sw.py>" screenshot
   ```
4. In the game, open the Mods menu (F10 or LB + RB), pick Keybinds, take a
   screenshot and check: title `Keybinds`, profile line from the bridge (or
   `Plugin not running`), empty `Bindings` area.
5. Close the page (Backspace or B) and check the game is back in its menu.
6. Check the logs:
   ```
   cat "<Plugin data folder>/falsekeys.log"
   tail -30 "<VISE log file>"
   cat "<Plugin data folder>/keybinds.json"
   cat "<Plugin data folder>/status.json"
   ```
7. With the DLL not installed (or removed from mods), the page must still open
   and show `Plugin not running`.
