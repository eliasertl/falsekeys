--!strict
-- falsekeys: the Keybinds page in VISE's shared Mods menu (F10 or LB + RB).
--
-- Shows the bindings of the active profile from the falsekeys DLL in four
-- tabs: Vehicles, On Foot, Menus & UI and Settings. Each tab lists action
-- groups and one row per action: `Move Left   A`. Rows are read-only for now.
--
-- Bridge: VISE's Luau sandbox has no file access, so the page reads the plugin
-- status through VISE's own command mailbox with vise.menu.poll_cmd(). The DLL
-- rewrites %LOCALAPPDATA%\VISE\custom_menu_cmd.json every second with
-- "owner":"falsekeys", a new "seq", the active profile name and its bindings.
-- This script never calls vise.menu.sync, so VISE treats it as a read-only
-- mailbox client. When no fresh payload with our owner marker arrives for
-- 6 seconds, the page shows "Plugin not running" and no keys. The page opens
-- and works without the DLL.

local UI = require("ui_kit")

local OWNER_MARKER = '"owner":"falsekeys"'
local POLL_EVERY_MS = 250
local STALE_AFTER_MS = 6000

type ActionDef = { id: string, label: string }
type GroupDef = { name: string, actions: { ActionDef } }
type TabDef = { name: string, groups: { GroupDef } }

-- The action table of the screen. The action ids match
-- crates/controls/src/actions.rs and the keys in keybinds.json.
local TABS: { TabDef } = {
    {
        name = "Vehicles",
        groups = {
            {
                name = "General",
                actions = {
                    { id = "veh_exit", label = "Exit Vehicle" },
                    { id = "veh_accelerate", label = "Accelerate" },
                    { id = "veh_brake", label = "Brake / Reverse" },
                    { id = "veh_steer_left", label = "Steer Left" },
                    { id = "veh_steer_right", label = "Steer Right" },
                    { id = "veh_handbrake", label = "Handbrake" },
                    { id = "veh_horn", label = "Horn" },
                    { id = "veh_headlights", label = "Headlights" },
                    { id = "veh_attack", label = "Drive-by Attack" },
                    { id = "veh_aim", label = "Drive-by Aim" },
                },
            },
            {
                name = "Cars",
                actions = {
                    { id = "car_boost", label = "Car Boost" },
                    { id = "car_duck", label = "Duck in Vehicle" },
                    { id = "car_reset", label = "Reset Vehicle" },
                    { id = "car_radio_menu", label = "Radio Menu" },
                },
            },
            {
                name = "Motorbikes",
                actions = {
                    { id = "bike_lean", label = "Lean" },
                    { id = "bike_rear_brake", label = "Rear Brake" },
                },
            },
            {
                name = "Aircraft",
                actions = {
                    { id = "air_throttle_up", label = "Throttle Up" },
                    { id = "air_throttle_down", label = "Throttle Down" },
                    { id = "air_yaw_left", label = "Yaw Left" },
                    { id = "air_yaw_right", label = "Yaw Right" },
                    { id = "air_pitch_down", label = "Pitch Down" },
                    { id = "air_pitch_up", label = "Pitch Up" },
                    { id = "air_roll_left", label = "Roll Left" },
                    { id = "air_roll_right", label = "Roll Right" },
                },
            },
            {
                name = "Boats",
                actions = {
                    { id = "boat_accelerate", label = "Boat Accelerate" },
                    { id = "boat_brake", label = "Boat Brake" },
                    { id = "boat_turn_left", label = "Boat Turn Left" },
                    { id = "boat_turn_right", label = "Boat Turn Right" },
                },
            },
        },
    },
    {
        name = "On Foot",
        groups = {
            {
                name = "Movement",
                actions = {
                    { id = "move_forward", label = "Move Forward" },
                    { id = "move_backward", label = "Move Backward" },
                    { id = "move_left", label = "Move Left" },
                    { id = "move_right", label = "Move Right" },
                    { id = "sprint", label = "Sprint" },
                    { id = "jump", label = "Jump" },
                    { id = "crouch", label = "Crouch" },
                },
            },
            {
                name = "Actions",
                actions = {
                    { id = "enter_vehicle", label = "Enter Vehicle" },
                    { id = "interact", label = "Interact" },
                    { id = "cover", label = "Take Cover" },
                    { id = "reload", label = "Reload" },
                    { id = "weapon_wheel", label = "Weapon Wheel" },
                    { id = "quick_throw", label = "Quick Throw" },
                    { id = "detonate", label = "Detonate" },
                    { id = "ping", label = "Ping" },
                    { id = "phone", label = "Phone" },
                    { id = "radar_mode", label = "Radar Mode" },
                    { id = "map", label = "Map" },
                },
            },
            {
                name = "Combat",
                actions = {
                    { id = "attack", label = "Attack" },
                    { id = "aim", label = "Aim" },
                },
            },
            {
                name = "Camera",
                actions = {
                    { id = "look_behind", label = "Look Behind" },
                    { id = "next_camera", label = "Next Camera" },
                },
            },
        },
    },
    {
        name = "Menus & UI",
        groups = {
            {
                name = "Navigation",
                actions = {
                    { id = "menu_up", label = "Up" },
                    { id = "menu_down", label = "Down" },
                    { id = "menu_left", label = "Left" },
                    { id = "menu_right", label = "Right" },
                    { id = "menu_accept", label = "Accept" },
                    { id = "menu_back", label = "Back" },
                    { id = "pause", label = "Pause Menu" },
                },
            },
            {
                name = "Map",
                actions = {
                    { id = "map_zoom_in", label = "Zoom In" },
                    { id = "map_zoom_out", label = "Zoom Out" },
                    { id = "map_waypoint", label = "Waypoint" },
                    { id = "map_marker", label = "Add Marker" },
                },
            },
            {
                name = "Weapon Wheel",
                actions = {
                    { id = "wheel_prev_item", label = "Previous Item" },
                    { id = "wheel_next_item", label = "Next Item" },
                    { id = "wheel_equip", label = "Equip Item" },
                    { id = "wheel_pills", label = "Pills" },
                    { id = "wheel_adrenaline", label = "Adrenaline" },
                },
            },
            {
                name = "Radio",
                actions = {
                    { id = "radio_prev", label = "Previous Station" },
                    { id = "radio_next", label = "Next Station" },
                    { id = "radio_toggle", label = "Radio On / Off" },
                },
            },
        },
    },
    {
        name = "Settings",
        groups = {},
    },
}

local connected = false
local profileName = ""
local versionName = ""
local bindings: { [string]: string } = {}
local lastRaw: string? = nil
local lastChangeMs = 0
local nowMs = 0
local lastPollMs = 0
local rowsDirty = false
local page: any = nil

-- Returns the string value of "key":"value" in a flat JSON payload.
local function read_string_field(raw: string, key: string): string?
    local prefix = '"' .. key .. '":"'
    local keyStart, keyEnd = string.find(raw, prefix, 1, true)
    if keyStart == nil or keyEnd == nil then
        return nil
    end
    local valueStart = keyEnd + 1
    local valueEnd = string.find(raw, '"', valueStart, true)
    if valueEnd == nil then
        return nil
    end
    return string.sub(raw, valueStart, valueEnd - 1)
end

-- Splits `text` on single-character `sep` (no pattern matching).
local function split(text: string, sep: string): { string }
    local out: { string } = {}
    local start = 1
    while true do
        local at = string.find(text, sep, start, true)
        if at == nil then
            table.insert(out, string.sub(text, start))
            break
        end
        table.insert(out, string.sub(text, start, at - 1))
        start = at + 1
    end
    return out
end

-- Parses `move_left=A;attack=Left Click|R` into the display strings.
local function parse_bindings(field: string): { [string]: string }
    local parsed: { [string]: string } = {}
    if #field == 0 then
        return parsed
    end
    for _, entry in split(field, ";") do
        local eq = string.find(entry, "=", 1, true)
        if eq ~= nil then
            local id = string.sub(entry, 1, eq - 1)
            local keys = split(string.sub(entry, eq + 1), "|")
            if #id > 0 and #keys > 0 and #keys[1] > 0 then
                parsed[id] = table.concat(keys, " + ")
            end
        end
    end
    return parsed
end

local function same_bindings(a: { [string]: string }, b: { [string]: string }): boolean
    for id, value in a do
        if b[id] ~= value then
            return false
        end
    end
    for id, value in b do
        if a[id] ~= value then
            return false
        end
    end
    return true
end

-- Reads the mailbox and updates the status: connected, profile, version, keys.
local function refresh_status()
    if vise == nil or vise.menu == nil or vise.menu.poll_cmd == nil then
        -- VISE API missing: fall through to the stale check below.
    else
        local ok, result = pcall(vise.menu.poll_cmd)
        if ok and type(result) == "string" and #result > 0 then
            local raw = result :: string
            if string.find(raw, OWNER_MARKER, 1, true) ~= nil then
                if raw ~= lastRaw then
                    lastRaw = raw
                    lastChangeMs = nowMs
                    if not connected then
                        connected = true
                        rowsDirty = true
                    end
                    local name = read_string_field(raw, "profile")
                    local nextName = if name ~= nil and #name > 0 then name else "No profile"
                    if nextName ~= profileName then
                        profileName = nextName
                        rowsDirty = true
                    end
                    local version = read_string_field(raw, "version")
                    local nextVersion = if version ~= nil then version else ""
                    if nextVersion ~= versionName then
                        versionName = nextVersion
                        rowsDirty = true
                    end
                    local field = read_string_field(raw, "bindings")
                    local nextBindings = if field ~= nil then parse_bindings(field) else {}
                    if not same_bindings(nextBindings, bindings) then
                        bindings = nextBindings
                        rowsDirty = true
                    end
                end
            end
        end
    end
    if connected and nowMs - lastChangeMs > STALE_AFTER_MS then
        connected = false
        rowsDirty = true
    end
end

local function profile_line(): string
    if not connected then
        return "Plugin not running"
    end
    if #profileName == 0 then
        return "No profile"
    end
    return profileName
end

local function keys_line(actionId: string): string
    if not connected then
        return "-"
    end
    return bindings[actionId] or "Unbound"
end

-- Rows of one tab: group headings and one row per action, or the settings.
local function build_rows(tabIndex: number): { any }
    local rows: { any } = {}
    if tabIndex <= #TABS then
        local tab = TABS[tabIndex]
        for _, group in tab.groups do
            table.insert(rows, UI.header(group.name))
            for _, action in group.actions do
                table.insert(rows, UI.info(action.label, keys_line(action.id)))
            end
        end
    end
    if #rows == 0 then
        table.insert(rows, UI.header("Profile"))
        table.insert(rows, UI.info("Profile", profile_line()))
        if connected then
            table.insert(rows, UI.header("About"))
            table.insert(rows, UI.info("Plugin", "falsekeys " .. versionName))
        end
    end
    return rows
end

local function refresh_rows()
    if page == nil then
        return
    end
    for i, tab in ipairs(page.tabs) do
        if tab.list ~= nil then
            tab.list:set_rows(build_rows(i))
        end
    end
end

local tabDefs: { any } = {}
for i, tab in ipairs(TABS) do
    table.insert(tabDefs, { name = tab.name, rows = build_rows(i) })
end

page = UI.page({
    title = "Keybinds",
    tabs = tabDefs,
    on_open = function(_p: any)
        -- Rebuild every tab, not only the shown one: the other tabs were built
        -- before the first bridge payload arrived.
        rowsDirty = false
        refresh_rows()
    end,
})

UI.register("Keybinds", page, { desc = "Keyboard and mouse bindings for falsekeys." })
vise.log("falsekeys: Keybinds page registered")

vise.on_tick(function(dt: number)
    nowMs += dt * 1000
    if nowMs - lastPollMs >= POLL_EVERY_MS then
        lastPollMs = nowMs
        refresh_status()
        if rowsDirty and page ~= nil and page.is_open then
            rowsDirty = false
            refresh_rows()
        end
    end
    UI.tick(dt)
end)
