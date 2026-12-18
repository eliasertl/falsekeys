--!strict
-- falsekeys: the Keybinds page in VISE's shared Mods menu (F10 or LB + RB).
--
-- This is the screen skeleton: it shows the title "Keybinds", one profile line
-- from the falsekeys DLL and an empty Bindings area. No bindings yet.
--
-- Bridge: VISE's Luau sandbox has no file access, so the page reads the plugin
-- status through VISE's own command mailbox with vise.menu.poll_cmd(). The DLL
-- rewrites %LOCALAPPDATA%\VISE\custom_menu_cmd.json every second with
-- "owner":"falsekeys", a new "seq" and the active profile name. This script
-- never calls vise.menu.sync, so VISE treats it as a read-only mailbox client.
-- When no fresh payload with our owner marker arrives for 6 seconds, the page
-- shows "Plugin not running". The page opens and works without the DLL.

local UI = require("ui_kit")

local OWNER_MARKER = '"owner":"falsekeys"'
local POLL_EVERY_MS = 250
local STALE_AFTER_MS = 6000

local connected = false
local profileName = ""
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

-- Reads the mailbox and updates "connected" and the profile name.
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

-- The page is an empty shell: the profile line, then the Bindings heading with
-- no rows under it yet.
local function build_rows(): { any }
    local rows: { any } = {
        UI.info("Profile", profile_line()),
        UI.header("Bindings"),
    }
    return rows
end

page = UI.page({
    title = "Keybinds",
    tabs = {
        { name = "Bindings", rows = build_rows() },
    },
    on_open = function(p: any)
        rowsDirty = false
        p:list():set_rows(build_rows())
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
            page:list():set_rows(build_rows())
        end
    end
    UI.tick(dt)
end)
