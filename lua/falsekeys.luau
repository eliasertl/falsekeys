--!strict
-- falsekeys: the Keybinds page in VISE's shared Mods menu (F10 or LB + RB).
--
-- Shows the bindings of the active profile from the falsekeys DLL in four
-- tabs: Vehicles, On Foot, Menus & UI and Settings. Each tab lists action
-- groups and one row per action: `Move Left   A`.
--
-- Rebinding: pick an action row (Enter / A), then press the new key or mouse
-- button. Backspace cancels. The page saves the request with vise.storage.set
-- (VISE's per-script storage file). The DLL polls that file, writes
-- keybinds.json, reloads it and sends the new bindings back in its status.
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
local Input = require("ui_kit_input")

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
                    { id = "veh_talk", label = "Lock On to Person (hold)" },
                    { id = "veh_melee_reload", label = "Vehicle Melee / Reload" },
                    { id = "veh_weapon_prev", label = "Vehicle Weapon Previous" },
                    { id = "veh_weapon_next", label = "Vehicle Weapon Next" },
                    { id = "veh_indicator_left", label = "Indicator Left" },
                    { id = "veh_indicator_right", label = "Indicator Right" },
                    { id = "pressure_meter", label = "Trigger Pressure (tap)" },
                },
            },
            {
                name = "Cars",
                actions = {
                    { id = "car_boost", label = "Car Boost" },
                    { id = "car_duck", label = "Duck in Vehicle" },
                    { id = "car_reset", label = "Reset Vehicle" },
                    { id = "car_radio_menu", label = "Radio Menu (open / close)" },
                },
            },
            {
                name = "Motorbikes",
                actions = {
                    { id = "bike_lean", label = "Lean" },
                },
            },
            {
                name = "Bicycles",
                actions = {
                    { id = "bike_rear_brake", label = "Rear Brake" },
                    { id = "bike_bell", label = "Bell" },
                    { id = "bike_jump", label = "Bike Jump" },
                    { id = "bike_sprint", label = "Bike Sprint" },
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
                    { id = "air_target_left", label = "Select Target Left" },
                    { id = "air_target_right", label = "Select Target Right" },
                    { id = "air_vertical_mode", label = "Vertical Flight Mode" },
                },
            },
            {
                name = "Boats",
                actions = {
                    { id = "boat_accelerate", label = "Boat Accelerate" },
                    { id = "boat_brake", label = "Boat Brake" },
                    { id = "boat_turn_left", label = "Boat Turn Left" },
                    { id = "boat_turn_right", label = "Boat Turn Right" },
                    { id = "boat_strafe", label = "Boat Strafe" },
                    { id = "boat_strafe_right", label = "Boat Strafe Right" },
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
                    { id = "holster", label = "Holster Weapon" },
                    { id = "foot_rest", label = "Rest" },
                    { id = "quick_use_item", label = "Quick Use Item" },
                    { id = "drop_weapon", label = "Drop Weapon" },
                    { id = "answer_phone", label = "Answer Phone / Scope" },
                    { id = "radio_menu_hold", label = "Radio Menu (hold)" },
                },
            },
            {
                name = "Combat",
                actions = {
                    { id = "attack", label = "Attack" },
                    { id = "aim", label = "Aim" },
                    { id = "focus_mode", label = "Focus Mode" },
                    { id = "switch_shoulder", label = "Switch Shoulder (Aim)" },
                    { id = "greet", label = "Greet / Positive Reply" },
                    { id = "interact_negative", label = "Dress / Taunt" },
                },
            },
            {
                name = "Weapons",
                actions = {
                    { id = "weapon_slot_1", label = "Unarmed" },
                    { id = "weapon_slot_2", label = "Melee" },
                    { id = "weapon_slot_3", label = "Sidearms" },
                    { id = "weapon_slot_4", label = "Gadgets" },
                    { id = "weapon_slot_5", label = "Long Guns" },
                    { id = "weapon_slot_6", label = "Throwables / Other" },
                    { id = "weapon_slot_7", label = "Slot 7" },
                    { id = "weapon_slot_8", label = "Slot 8" },
                    { id = "weapon_slot_9", label = "Slot 9" },
                    { id = "weapon_prev", label = "Previous Weapon" },
                    { id = "weapon_next", label = "Next Weapon" },
                },
            },
            {
                name = "Camera",
                actions = {
                    { id = "look_behind", label = "Look Behind" },
                    { id = "next_camera", label = "Next Camera" },
                    { id = "zoom_in", label = "Scope Zoom In" },
                    { id = "zoom_out", label = "Scope Zoom Out" },
                },
            },
            {
                name = "Parachute",
                actions = {
                    { id = "para_pitch_forward", label = "Pitch Forward" },
                    { id = "para_pitch_back", label = "Pitch Back" },
                    { id = "para_turn_left", label = "Turn Left" },
                    { id = "para_turn_right", label = "Turn Right" },
                    { id = "para_deploy", label = "Deploy / Smoke" },
                    { id = "para_detach", label = "Detach" },
                    { id = "para_holster", label = "Holster in Parachute" },
                    { id = "para_brake_left", label = "Left Brake" },
                    { id = "para_brake_right", label = "Right Brake" },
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
                    { id = "menu_nav_up", label = "Navigate Up" },
                    { id = "menu_nav_down", label = "Navigate Down" },
                    { id = "menu_nav_left", label = "Navigate Left" },
                    { id = "menu_nav_right", label = "Navigate Right" },
                    { id = "menu_up", label = "Up" },
                    { id = "menu_down", label = "Down" },
                    { id = "menu_left", label = "Left" },
                    { id = "menu_right", label = "Right" },
                    { id = "menu_accept", label = "Accept" },
                    { id = "menu_back", label = "Back" },
                    { id = "pause", label = "Pause Menu" },
                    { id = "menu_tab_prev", label = "Previous Tab" },
                    { id = "menu_tab_next", label = "Next Tab" },
                    { id = "menu_subtab_prev", label = "Previous Sub-tab" },
                    { id = "menu_subtab_next", label = "Next Sub-tab" },
                    { id = "menu_option", label = "Option / Add Marker" },
                    { id = "menu_extra_option", label = "Extra Option" },
                    { id = "menu_delete", label = "Delete" },
                    { id = "menu_scroll_up", label = "Scroll Up" },
                    { id = "menu_scroll_down", label = "Scroll Down" },
                },
            },
            {
                name = "Map",
                actions = {
                    { id = "map_zoom_in", label = "Zoom In" },
                    { id = "map_zoom_out", label = "Zoom Out" },
                    { id = "map_waypoint", label = "Waypoint" },
                    { id = "map_marker", label = "Add Marker" },
                    { id = "map_recenter", label = "Recenter Map" },
                    { id = "map_2d_view", label = "2D Map View" },
                    { id = "map_select", label = "Select / Close Map" },
                    { id = "map_tab_prev", label = "Previous Tab (Map)" },
                    { id = "map_tab_next", label = "Next Tab (Map)" },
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
                    { id = "wheel_next_page", label = "Weapons / Items View" },
                    { id = "wheel_drop", label = "Drop Item" },
                    { id = "wheel_stats", label = "Toggle Stats" },
                    { id = "wheel_tray_left", label = "Tray Left" },
                    { id = "wheel_tray_right", label = "Tray Right" },
                    { id = "wheel_up", label = "Flashlight / Audio Up" },
                    { id = "wheel_down", label = "Audio Down" },
                },
            },
            {
                name = "Radio",
                actions = {
                    { id = "radio_prev", label = "Previous Station" },
                    { id = "radio_next", label = "Next Station" },
                    { id = "radio_toggle", label = "Radio On / Off" },
                    { id = "radio_tabs", label = "Hold + Wheel: Tabs" },
                    { id = "radio_episodes", label = "View Episodes (On Demand)" },
                },
            },
            {
                name = "Lockpicking Minigames",
                actions = {
                    { id = "lockpick_up", label = "Left Stick Up" },
                    { id = "lockpick_down", label = "Left Stick Down" },
                    { id = "lockpick_left", label = "Left Stick Left" },
                    { id = "lockpick_right", label = "Left Stick Right" },
                    { id = "lockpick_stick_click", label = "Left Stick Click" },
                    { id = "lockpick_right_stick_click", label = "Right Stick Click" },
                    { id = "lockpick_abort", label = "Abort" },
                    { id = "lockpick_trigger", label = "Snap Gun Trigger" },
                },
            },
        },
    },
    {
        name = "Settings",
        groups = {
            {
                name = "Keybinds",
                actions = {
                    { id = "open_keybinds", label = "Open Keybinds Menu" },
                },
            },
        },
    },
}

local connected = false
local profileName = ""
local profileNames: { string } = {}
local versionName = ""
local bindings: { [string]: string } = {}
local bindingKeys: { [string]: { string } } = {}
local lastRaw: string? = nil
local lastChangeMs = 0
local nowMs = 0
local lastPollMs = 0
local rowsDirty = false
local page: any = nil

-- Key codes (Windows virtual-key codes) the page can bind, and their names.
-- The names are the key names stored in keybinds.json. The mouse wheel is not
-- a button and is not captured.
local VK_NAMES: { [number]: string } = {
    [1] = "Left Click", [2] = "Right Click", [4] = "Middle Click", [5] = "Mouse 4", [6] = "Mouse 5",
    [8] = "Backspace", [9] = "Tab", [13] = "Enter", [16] = "Left Shift", [17] = "Left Ctrl",
    [18] = "Left Alt", [19] = "Pause", [20] = "Caps Lock", [27] = "Esc", [32] = "Space",
    [33] = "Page Up", [34] = "Page Down", [35] = "End", [36] = "Home",
    [37] = "Left Arrow", [38] = "Up Arrow", [39] = "Right Arrow", [40] = "Down Arrow",
    [45] = "Insert", [46] = "Delete",
    [48] = "0", [49] = "1", [50] = "2", [51] = "3", [52] = "4", [53] = "5", [54] = "6", [55] = "7", [56] = "8", [57] = "9",
    [65] = "A", [66] = "B", [67] = "C", [68] = "D", [69] = "E", [70] = "F", [71] = "G", [72] = "H", [73] = "I",
    [74] = "J", [75] = "K", [76] = "L", [77] = "M", [78] = "N", [79] = "O", [80] = "P", [81] = "Q", [82] = "R",
    [83] = "S", [84] = "T", [85] = "U", [86] = "V", [87] = "W", [88] = "X", [89] = "Y", [90] = "Z",
    [96] = "Num 0", [97] = "Num 1", [98] = "Num 2", [99] = "Num 3", [100] = "Num 4", [101] = "Num 5",
    [102] = "Num 6", [103] = "Num 7", [104] = "Num 8", [105] = "Num 9",
    [106] = "Num *", [107] = "Num +", [109] = "Num -", [110] = "Num .", [111] = "Num /",
    [112] = "F1", [113] = "F2", [114] = "F3", [115] = "F4", [116] = "F5", [117] = "F6",
    [118] = "F7", [119] = "F8", [120] = "F9", [121] = "F10", [122] = "F11", [123] = "F12",
    [124] = "F13", [125] = "F14",
    [144] = "Num Lock", [145] = "Scroll Lock",
    [186] = ";", [187] = "=", [188] = ",", [189] = "-", [190] = ".", [191] = "/", [192] = "`",
    [219] = "[", [220] = "\\", [221] = "]", [222] = "'",
}
local VK_ORDER: { number } = {}
local VK_BY_NAME: { [string]: number } = {}
for vk, name in pairs(VK_NAMES) do
    table.insert(VK_ORDER, vk)
    VK_BY_NAME[name] = vk
end
table.sort(VK_ORDER)

local VK_BACKSPACE = 8
local VK_DELETE = 46

-- Premade profile names offered by the Settings tab, like outfit names.
local PREMADE_PROFILE_NAMES: { string } = {
    "Casual", "Street", "Formal", "Beach", "Night Out", "Sport",
}

-- The action that is waiting for a key press, and the tab it is on.
local pending: { id: string, label: string, phase: string }? = nil
local ACTION_TAB: { [string]: number } = {}
local rebindSeq = 0

-- Mouse settings from the status payload's `mouse` field:
-- sensitivity=1;aimSensitivity=0.7;verticalSensitivity=1;invertY=0;menuHover=1
local mouse: { [string]: string } = {
    sensitivity = "1",
    aimSensitivity = "0.7",
    verticalSensitivity = "1",
    invertY = "0",
    menuHover = "1",
}
local MOUSE_SENSITIVITY_OPTIONS: { string } = { "0.25", "0.5", "0.75", "1", "1.25", "1.5", "2", "3" }
local MOUSE_AIM_OPTIONS: { string } = { "0.25", "0.5", "0.7", "1", "1.25", "1.5", "2" }
local MOUSE_VERTICAL_OPTIONS: { string } = { "0.25", "0.5", "0.75", "1", "1.25", "1.5", "2" }

-- The last rebind or reset sequence number saved in VISE's storage.
do
    if vise ~= nil and vise.storage ~= nil and vise.storage.get ~= nil then
        for _, storageKey in { "rebind", "reset", "profile", "mouse" } do
            local ok, saved = pcall(vise.storage.get, storageKey)
            if ok and type(saved) == "string" then
                local sep = string.find(saved, "|", 1, true)
                if sep ~= nil then
                    local n = tonumber(string.sub(saved, 1, sep - 1))
                    if n ~= nil and n > rebindSeq then
                        rebindSeq = n
                    end
                end
            end
        end
    end
end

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

-- Parses `move_left=A;attack=Left Click|R` into display strings and key
-- lists (one action can hold several keys).
local function parse_bindings(field: string): { display: { [string]: string }, keys: { [string]: { string } } }
    local parsed: { [string]: string } = {}
    local lists: { [string]: { string } } = {}
    if #field == 0 then
        return { display = parsed, keys = lists }
    end
    for _, entry in split(field, ";") do
        local eq = string.find(entry, "=", 1, true)
        if eq ~= nil then
            local id = string.sub(entry, 1, eq - 1)
            local keys = split(string.sub(entry, eq + 1), "|")
            if #id > 0 and #keys > 0 and #keys[1] > 0 then
                parsed[id] = table.concat(keys, " + ")
                lists[id] = keys
            end
        end
    end
    return { display = parsed, keys = lists }
end

local function action_has_key(actionId: string, key: string): boolean
    local keys = bindingKeys[actionId]
    if keys == nil then
        return false
    end
    for _, existing in keys do
        if existing == key then
            return true
        end
    end
    return false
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
                    local profilesField = read_string_field(raw, "profiles")
                    local nextNames: { string } = {}
                    if profilesField ~= nil and #profilesField > 0 then
                        for _, name in split(profilesField, "|") do
                            if #name > 0 then
                                table.insert(nextNames, name)
                            end
                        end
                    end
                    local sameNames = #nextNames == #profileNames
                    if sameNames then
                        for i, name in ipairs(nextNames) do
                            if profileNames[i] ~= name then
                                sameNames = false
                                break
                            end
                        end
                    end
                    if not sameNames then
                        profileNames = nextNames
                        rowsDirty = true
                    end
                    local version = read_string_field(raw, "version")
                    local nextVersion = if version ~= nil then version else ""
                    if nextVersion ~= versionName then
                        versionName = nextVersion
                        rowsDirty = true
                    end
                    local field = read_string_field(raw, "bindings")
                    local nextBindings: { [string]: string } = {}
                    local nextKeys: { [string]: { string } } = {}
                    if field ~= nil then
                        local maps = parse_bindings(field)
                        nextBindings = maps.display
                        nextKeys = maps.keys
                    end
                    if not same_bindings(nextBindings, bindings) then
                        bindings = nextBindings
                        bindingKeys = nextKeys
                        rowsDirty = true
                    end
                    local mouseField = read_string_field(raw, "mouse")
                    if mouseField ~= nil then
                        local nextMouse: { [string]: string } = {
                            sensitivity = "1",
                            aimSensitivity = "0.7",
                            verticalSensitivity = "1",
                            invertY = "0",
                            menuHover = "1",
                        }
                        for _, entry in split(mouseField, ";") do
                            local eq = string.find(entry, "=", 1, true)
                            if eq ~= nil then
                                nextMouse[string.sub(entry, 1, eq - 1)] = string.sub(entry, eq + 1)
                            end
                        end
                        if not same_bindings(nextMouse, mouse) then
                            mouse = nextMouse
                            rowsDirty = true
                        end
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
    if pending ~= nil and pending.id == actionId then
        return "Press a key..."
    end
    return bindings[actionId] or "Unbound"
end

-- Starts waiting for a new key for one action.
local function begin_rebind(actionId: string, label: string)
    if not connected then
        return
    end
    pending = { id = actionId, label = label, phase = "release" }
    -- Stop the menu's own keyboard input while the key is captured.
    Input.keyboard(false)
    rowsDirty = true
end

-- Stops waiting for a key and gives the keyboard back to the menu.
local function end_rebind()
    if pending == nil then
        return
    end
    pending = nil
    Input.keyboard(true)
    Input.settle()
    rowsDirty = true
end

-- Saves `seq|action|add|key` or `seq|action|remove|key` in VISE's storage
-- file, for the DLL to pick up.
local function send_rebind(actionId: string, key: string, op: string): boolean
    if vise == nil or vise.storage == nil or vise.storage.set == nil then
        return false
    end
    rebindSeq += 1
    local command = tostring(rebindSeq) .. "|" .. actionId .. "|" .. op .. "|" .. key
    local ok, result = pcall(vise.storage.set, "rebind", command)
    if ok and result ~= false then
        vise.log("falsekeys: rebind " .. actionId .. " " .. op .. " " .. key)
        return true
    end
    vise.log("falsekeys: cannot save rebind command")
    return false
end

-- Saves `seq|action ids` (or `seq|*` for all) in VISE's storage file, for
-- the DLL to restore the default keys.
local function send_reset(actionIds: { string }): boolean
    if vise == nil or vise.storage == nil or vise.storage.set == nil then
        return false
    end
    rebindSeq += 1
    local target = if #actionIds == 0 then "*" else table.concat(actionIds, ",")
    local command = tostring(rebindSeq) .. "|" .. target
    local ok, result = pcall(vise.storage.set, "reset", command)
    if ok and result ~= false then
        vise.log("falsekeys: reset " .. target)
        return true
    end
    vise.log("falsekeys: cannot save reset command")
    return false
end

-- Saves `seq|switch|Name` or `seq|new|Name` in VISE's storage file, for the
-- DLL to switch or create a profile.
local function send_profile(kind: string, name: string): boolean
    if vise == nil or vise.storage == nil or vise.storage.set == nil then
        return false
    end
    rebindSeq += 1
    local command = tostring(rebindSeq) .. "|" .. kind .. "|" .. name
    local ok, result = pcall(vise.storage.set, "profile", command)
    if ok and result ~= false then
        vise.log("falsekeys: profile " .. kind .. " " .. name)
        return true
    end
    vise.log("falsekeys: cannot save profile command")
    return false
end

-- Saves `seq|field|value` in VISE's storage file, for the DLL to change a
-- mouse setting.
local function send_mouse(field: string, value: string): boolean
    if vise == nil or vise.storage == nil or vise.storage.set == nil then
        return false
    end
    rebindSeq += 1
    local command = tostring(rebindSeq) .. "|" .. field .. "|" .. value
    local ok, result = pcall(vise.storage.set, "mouse", command)
    if ok and result ~= false then
        vise.log("falsekeys: mouse " .. field .. " " .. value)
        return true
    end
    vise.log("falsekeys: cannot save mouse command")
    return false
end

-- The next free "Profile N" name.
local function next_profile_name(): string
    local n = 1
    while true do
        local candidate = "Profile " .. tostring(n)
        if table.find(profileNames, candidate) == nil then
            return candidate
        end
        n += 1
    end
end

-- One tick of key capture while an action row waits for its new key.
local function poll_capture()
    if pending == nil then
        return
    end
    if vise == nil or vise.input == nil or vise.input.is_key_down == nil then
        end_rebind()
        return
    end
    if pending.phase == "release" then
        -- Wait until the key that picked the row is let go.
        for _, vk in ipairs(VK_ORDER) do
            local ok, down = pcall(vise.input.is_key_down, vk)
            if ok and down == true then
                return
            end
        end
        pending.phase = "capture"
        return
    end
    for _, vk in ipairs(VK_ORDER) do
        local ok, pressed = pcall(vise.input.just_pressed, vk)
        if ok and pressed == true then
            if vk == VK_BACKSPACE then
                end_rebind()
                return
            end
            if vk == VK_DELETE then
                local actionId = pending.id
                end_rebind()
                send_reset({ actionId })
                return
            end
            local actionId = pending.id
            local keyName = VK_NAMES[vk]
            -- A key that is already on the action is removed; a new key is
            -- added. This way an action can hold several keys.
            local op = if action_has_key(actionId, keyName) then "remove" else "add"
            end_rebind()
            send_rebind(actionId, keyName, op)
            return
        end
    end
end

-- Adds a choice row for one mouse sensitivity value from a preset list.
local function add_mouse_choice(rows: { any }, label: string, field: string, presets: { string })
    local current = mouse[field] or ""
    local options: { string } = {}
    for _, value in presets do
        table.insert(options, value)
    end
    local index = table.find(options, current)
    if index == nil then
        table.insert(options, 1, current)
        index = 1
    end
    table.insert(rows, UI.choice(label, options, index, function(choice: string, _index: number)
        if choice ~= current then
            send_mouse(field, choice)
        end
    end))
end

-- Rows of one tab: group headings and one row per action, or the settings.
local function build_rows(tabIndex: number): { any }
    local rows: { any } = {}
    if tabIndex <= #TABS then
        local tab = TABS[tabIndex]
        if pending ~= nil and ACTION_TAB[pending.id] == tabIndex then
            table.insert(rows, UI.info("Rebind " .. pending.label, "Press a key to add or remove it, Delete resets, Backspace cancels"))
        end
        for _, group in tab.groups do
            table.insert(rows, UI.header(group.name))
            for _, action in group.actions do
                table.insert(rows, UI.action(action.label, function()
                    begin_rebind(action.id, action.label)
                end, { id = action.id, badge = keys_line(action.id) }))
            end
            local groupIds: { string } = {}
            for _, action in group.actions do
                table.insert(groupIds, action.id)
            end
            table.insert(rows, UI.action("Reset " .. group.name .. " to Defaults", function()
                send_reset(groupIds)
            end, { badge = "Reset" }))
        end
    end
    if tabIndex == #TABS then
        table.insert(rows, UI.header("Mouse"))
        add_mouse_choice(rows, "Sensitivity", "sensitivity", MOUSE_SENSITIVITY_OPTIONS)
        add_mouse_choice(rows, "Aim Sensitivity", "aimSensitivity", MOUSE_AIM_OPTIONS)
        add_mouse_choice(rows, "Vertical Sensitivity", "verticalSensitivity", MOUSE_VERTICAL_OPTIONS)
        local invertOn = mouse["invertY"] == "1"
        table.insert(rows, UI.action("Invert Y", function()
            send_mouse("invertY", if invertOn then "0" else "1")
        end, { badge = if invertOn then "On" else "Off" }))
        local hoverOn = mouse["menuHover"] ~= "0"
        table.insert(rows, UI.action("Menu Hover", function()
            send_mouse("menuHover", if hoverOn then "0" else "1")
        end, { badge = if hoverOn then "On" else "Off" }))
        table.insert(rows, UI.header("Profiles"))
        if connected and #profileNames > 0 then
            local activeIndex = table.find(profileNames, profileName) or 1
            table.insert(rows, UI.choice("Active Profile", profileNames, activeIndex, function(label: string, _index: number)
                if label ~= profileName then
                    send_profile("switch", label)
                end
            end))
            local renameOptions: { string } = {}
            for _, preset in PREMADE_PROFILE_NAMES do
                table.insert(renameOptions, preset)
            end
            local renameIndex = table.find(renameOptions, profileName)
            if renameIndex == nil then
                table.insert(renameOptions, 1, profileName)
                renameIndex = 1
            end
            table.insert(rows, UI.choice("Profile Name", renameOptions, renameIndex, function(label: string, _index: number)
                if label ~= profileName then
                    send_profile("rename", label)
                end
            end))
            table.insert(rows, UI.action("New Profile", function()
                send_profile("new", next_profile_name())
            end, { badge = next_profile_name() }))
            if #profileNames > 1 then
                table.insert(rows, UI.action("Delete Profile", function()
                    send_profile("delete", profileName)
                end, { badge = "Delete" }))
            end
        else
            table.insert(rows, UI.info("Profile", profile_line()))
        end
        if connected then
            table.insert(rows, UI.header("About"))
            table.insert(rows, UI.info("Plugin", "falsekeys " .. versionName))
        end
        table.insert(rows, UI.header("Defaults"))
        table.insert(rows, UI.action("Reset All to Defaults", function()
            send_reset({})
        end, { badge = "Reset" }))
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

for i, tab in ipairs(TABS) do
    for _, group in tab.groups do
        for _, action in group.actions do
            ACTION_TAB[action.id] = i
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
    on_close = function(_p: any)
        end_rebind()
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
    if pending ~= nil and page ~= nil and page.is_open then
        poll_capture()
    end
    -- The Settings shortcut opens or closes the Keybinds page directly.
    if pending == nil and connected and page ~= nil and vise ~= nil and vise.input ~= nil
        and vise.input.just_pressed ~= nil then
        local shortcutKeys = bindingKeys["open_keybinds"]
        if shortcutKeys ~= nil then
            for _, keyName in shortcutKeys do
                local vk = VK_BY_NAME[keyName]
                if vk ~= nil then
                    local ok, pressed = pcall(vise.input.just_pressed, vk)
                    if ok and pressed == true then
                        UI.toggle_open(page)
                        break
                    end
                end
            end
        end
    end
    UI.tick(dt)
end)
