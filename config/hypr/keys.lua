local mod = "SUPER"
local terminal = "kitty"
local launcher = "fuzzel"
local files = "thunar"

local function command(key, action, options)
    hl.bind(key, hl.dsp.exec_cmd(action), options)
end

command(mod .. " + Return", terminal)
command(mod .. " + D", launcher)
command(mod .. " + E", files)
command(mod .. " + L", "hyprlock")
command(mod .. " + SHIFT + R", "hyprctl reload")
command(mod .. " + SHIFT + S", "arch-dotfiles-screenshot")
hl.bind(mod .. " + Q", hl.dsp.window.close())
hl.bind(mod .. " + F", hl.dsp.window.fullscreen())
hl.bind(mod .. " + V", hl.dsp.window.float({ action = "toggle" }))
hl.bind(mod .. " + SHIFT + Escape", hl.dsp.exit())
hl.bind(mod .. " + mouse:272", hl.dsp.window.drag(), { mouse = true })
hl.bind(mod .. " + mouse:273", hl.dsp.window.resize(), { mouse = true })

local directions = { H = "left", J = "down", K = "up", L = "right" }
for key, direction in pairs(directions) do
    hl.bind(mod .. " + CTRL + " .. key, hl.dsp.focus({ direction = direction }))
    hl.bind(mod .. " + CTRL + SHIFT + " .. key, hl.dsp.window.move({ direction = direction }))
end

for workspace = 1, 9 do
    hl.bind(mod .. " + " .. workspace, hl.dsp.focus({ workspace = workspace }))
    hl.bind(mod .. " + SHIFT + " .. workspace, hl.dsp.window.move({ workspace = workspace }))
end

local repeatable = { locked = true, repeating = true }
local locked = { locked = true }
command("XF86AudioRaiseVolume", "wpctl set-volume -l 1 @DEFAULT_AUDIO_SINK@ 5%+", repeatable)
command("XF86AudioLowerVolume", "wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%-", repeatable)
command("XF86AudioMute", "wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle", locked)
command("XF86AudioMicMute", "wpctl set-mute @DEFAULT_AUDIO_SOURCE@ toggle", locked)
command("XF86MonBrightnessUp", "brightnessctl --class=backlight --min-value=1 set +5%", repeatable)
command("XF86MonBrightnessDown", "brightnessctl --class=backlight --min-value=1 set 5%-", repeatable)
command("XF86AudioPlay", "playerctl play-pause", locked)
command("XF86AudioNext", "playerctl next", locked)
command("XF86AudioPrev", "playerctl previous", locked)
