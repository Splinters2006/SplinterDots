local theme = require("theme")

hl.monitor({ output = "", mode = "preferred", position = "auto", scale = 1 })
hl.config({
    general = {
        layout = "dwindle",
        gaps_in = 4,
        gaps_out = 8,
        border_size = 2,
        ["col.active_border"] = theme.accent,
        ["col.inactive_border"] = theme.border,
    },
    decoration = {
        rounding = 8,
        blur = { enabled = false },
        shadow = { enabled = false },
    },
    animations = { enabled = false },
    input = {
        kb_layout = "us",
        follow_mouse = 1,
        touchpad = {
            natural_scroll = true,
            tap_to_click = true,
            disable_while_typing = true,
        },
    },
    misc = {
        disable_hyprland_logo = true,
        disable_splash_rendering = true,
        force_default_wallpaper = 0,
        background_color = theme.background,
    },
})

require("keys")

local config = os.getenv("ARCH_DOTFILES_CONFIG")
if config then
    local override = io.open(config .. "/hypr/local.lua", "r")
    if override then
        override:close()
        dofile(config .. "/hypr/local.lua")
    end
end

hl.on("hyprland.start", function()
    hl.exec_cmd("quickshell -c desktop")
    hl.exec_cmd("mako")
end)
