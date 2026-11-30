# Arch dotfiles

A standalone Hyprland profile with Zsh, Kitty, a compact Quickshell bar, Fuzzel,
Mako, and Hyprlock. The default desktop uses a solid background, no blur, no
animations, and a bar driven by Hyprland, PipeWire, and UPower events.

## Try it

Run these from the checkout.

```sh
./bin/profile shell      # open a Zsh session
./bin/profile terminal   # open a Kitty window using the new Zsh config
./bin/profile verify     # parse the Hyprland Lua configuration
```

For the desktop, exit the graphical session, log in on a TTY, and run
`./bin/profile desktop`. Leave the profile with **Super+Shift+Escape** and
start your usual session again. The launcher uses its own XDG config directory
under `~/.local/state/arch-dotfiles/desktop-config` by default. Applications
started from this desktop inherit that config directory, so their settings may
appear fresh. The normal session still uses its regular config directory.
Zsh history lives in `~/.local/state/arch-dotfiles/zsh/history` by default.

The desktop needs Hyprland with Lua config support, Quickshell, Zsh, Kitty,
Fuzzel, Mako, and Hyprlock. Thunar enables the file manager shortcut.
Grim, Slurp, and wl-clipboard enable the screenshot shortcut. WirePlumber,
brightnessctl, and playerctl enable the corresponding hardware shortcuts.
Starship is optional.

## Customize

| Area | Where to edit |
| --- | --- |
| Window gaps, layout, output defaults, input, and effects | `config/hypr/hyprland.lua` |
| Desktop background and window borders | `config/hypr/theme.lua` |
| Keybindings, launcher, terminal, and file manager | `config/hypr/keys.lua` |
| Bar placement, height, fonts, colors, clock format, and widget visibility | `config/quickshell/desktop/Settings.qml` |
| Bar layout and widgets | `config/quickshell/desktop/shell.qml` |
| Prompt | `config/starship.toml` |
| Shell aliases and defaults | `config/zsh/.zshrc` |
| Terminal, launcher, notifications, and lock screen | `config/kitty/kitty.conf`, `config/fuzzel/fuzzel.ini`, `config/mako/config`, and `config/hypr/hyprlock.conf` |

Create `config/hypr/local.lua` for machine-specific overrides, such as
`hl.config({ input = { kb_layout = "us,de" } })`, or add a monitor rule there.
Create `config/zsh/local.zsh` for personal aliases and exports. Set
`ARCH_DOTFILES_STARSHIP=0` there to use the built-in prompt or
`ARCH_DOTFILES_ZOXIDE=1` to enable installed zoxide. Create
`config/kitty/local.conf` to override Kitty defaults. Git ignores all three
local files.

## Default keys

| Shortcut | Action |
| --- | --- |
| Super+Enter / Super+D / Super+E | Terminal / launcher / files |
| Super+Q / Super+F / Super+V | Close / fullscreen / float |
| Super+1–9 / Super+Shift+1–9 | Switch workspace / move window |
| Super+Ctrl+H/J/K/L | Focus in a direction |
| Super+Ctrl+Shift+H/J/K/L | Move in a direction |
| Super+L | Lock |
| Super+Shift+S | Copy a selected screenshot to the clipboard |
| Super+Shift+R / Super+Shift+Escape | Reload / exit |
