# Arch dotfiles

A standalone Arch desktop profile with River, rrwm tiling, Zsh,
Kitty, Fuzzel, Mako, and Swaylock. River uses a solid background and disables
rrwm animations by default. The profile includes a compact GTK panel.

## Try it

Run these from the checkout.

```sh
./bin/profile shell      # open a Zsh session
./bin/profile terminal   # open a Kitty window using the new Zsh config
```

The River profile uses Arch's [River package](https://archlinux.org/packages/extra/x86_64/river/)
and [rrwm](https://github.com/cap153/rrwm) for split-based tiling. The rrwm
binary is available through the AUR.

```sh
sudo pacman -Syu --needed river swaylock swaybg fuzzel mako kitty zsh
yay -S --needed rrwm-bin
```

Log in on a TTY after leaving your graphical session and run
`./bin/profile desktop` (or `./bin/profile river`). Use
**Super+Shift+Escape** to exit. A Kitty window opens at startup.

The launcher uses its own XDG config directory under
`~/.local/state/arch-dotfiles/desktop-config` by default. Applications launched
there inherit that directory and may show fresh settings. rrwm reads a fixed
path, so the launcher adds a symlink at `~/.config/river/rrwm.toml` and preserves
any file already at that path. Zsh history lives
under `~/.local/state/arch-dotfiles/zsh` by default.

Thunar enables the file manager shortcut. Grim, Slurp, and wl-clipboard
enable the screenshot shortcut. WirePlumber, brightnessctl, and playerctl
enable the corresponding hardware shortcuts. Starship is optional.

## Bar

The panel shows the active app, clock, volume, and battery with symbolic icons. The Clock shows time only. Add the Date widget to display the date separately.
Scroll over speaker, microphone, or brightness to adjust it. Click speaker or microphone to toggle mute. Click brightness for a slider. The network widget shows the connection name and opens `nmtui` in Kitty. Battery appears when available. **Apps** opens Fuzzel and **Settings** opens
Dotfiles Home. The Bluetooth button opens Overskride when installed. The panel is enabled by default and launches from the River startup script.

```sh
sudo pacman -Syu --needed gtk4-layer-shell python-gobject
~/arch-dotfiles/bin/profile bar
```

Run the second command from a River terminal to start the panel in the current
session. In **Dotfiles Home → Status bar**, add widgets to the left, center, or
right, then drag each widget by its handle to reorder it or move it across groups.
The searchable catalog also includes **Custom widget**, where you can set a
label, icon, and optional command to run on click.
The catalog includes system monitors, microphone and speaker controls, and
shortcuts for apps, files, screenshot, and lock. The same page controls
height, spacing, icon size, clock style, and the active-app label width.
The Performance widget combines the metrics selected under its options. GPU
and temperature details are shown when the relevant driver reports them. Saving refreshes the
bar and applies wallpaper changes during the session.

For direct edits, the ordered `left`, `center`, and `right` lists live in
`config/bar/settings.toml`. Colors live in `config/bar/style.css`. Set
`enabled = false` to disable the panel on the next launch.

## Dotfiles Home

Click **Settings** in the bar or press **Super+W** to open Dotfiles Home.
Choose a card for wallpaper, the status bar, windows, touchpad, terminal,
launcher, or notifications. **Keybinds** lets you add, edit, or remove keyboard, mouse, and resize-mode bindings, and
**Advanced** opens the profile’s configuration files for direct editing.
Put pictures in `wallpapers/` or use **Import picture** in the Background page. The page shows thumbnails and previews the selected picture before you save. The app needs `python-gobject` and `gtk4`.

Use **Save changes** to apply a page’s edits. The page tells you whether to
reopen an app, reload rrwm, or sign out and back in. **Undo last save** is
available on that page while Dotfiles Home stays open. **Super+Shift+W**
opens the rrwm TOML directly in your terminal editor.

| Area | Where to edit |
| --- | --- |
| Keybinds, gaps, borders, window rules, and outputs | `config/river/rrwm.toml` |
| Startup programs and background | `config/river/init` and `config/river/background` |
| Prompt | `config/starship.toml` |
| Shell aliases and defaults | `config/zsh/.zshrc` |
| Terminal, launcher, notifications, and lock screen | `config/kitty/kitty.conf`, `config/fuzzel/fuzzel.ini`, `config/mako/config`, and `config/swaylock/config` |

Create `config/river/local.sh` for local environment settings or startup
commands. Set `RIVER_WALLPAPER="$HOME/Pictures/wallpaper.jpg"` there to choose a
fallback image before saving a wallpaper in Dotfiles Home. Create `config/zsh/local.zsh` for personal aliases and exports. Set
`ARCH_DOTFILES_STARSHIP=0` there to use the built-in prompt or
`ARCH_DOTFILES_ZOXIDE=1` to enable installed zoxide. Create
`config/kitty/local.conf` to override Kitty defaults. Git ignores all three
local files.

## Mouse and touchpad

**Dotfiles Home → Mouse and touchpad** controls sensitivity, mouse acceleration,
scroll direction for each device, and pointer size. Motion and scrolling change
on save. Pointer size takes effect next sign-in, including on compositor-drawn
cursors after you build the custom rrwm version.

The profile starts with mouse acceleration off and natural touchpad scrolling
on. Local overrides `RIVER_MOUSE_ACCEL` and `RIVER_NATURAL_SCROLL` still take
precedence. The input helper builds on first use with a C compiler, pkg-config,
and Wayland's scanner.

## River keys

| Shortcut | Action |
| --- | --- |
| Super+T | Open Kitty |
| Super+R / Super+E / Super+B | Fuzzel / Thunar / Zen |
| Super+S / Super+D | Spotify / Vesktop |
| Super+C | Toggle Bluetooth call mode using the installed SplinterDots helper |
| Super+W / Super+Shift+W | Open customization / edit rrwm TOML |
| Super+Q / Super+F / Super+Space | Close / fullscreen / float |
| Super+Arrow / Super+Shift+Arrow | Focus / move a window in that direction |
| Super+1–5 / Super+Shift+1–5 | Switch workspace / move window to workspace |
| Super+Tab / Super+Shift+Tab | Next / previous workspace |
| Super+L | Lock |
| Super+Shift+S | Copy a selected screenshot to the clipboard |
| Super+Shift+R / Super+Shift+Escape | Reload / exit |
| Super+left drag / Super+right drag | Move and snap / resize in place (custom rrwm build) |
| Laptop keys | Speaker and mic mute, volume, display and keyboard backlight, and media controls |

The Workspaces widget highlights the current workspace and lets you click any of the five slots. rrwm has no documented equivalent for
Hyprland's pin action on Super+Shift+T, or for its per-binding lock and
repeat flags on the laptop keys.

## Hover focus and window dragging

`./bin/build-rrwm-hover` builds rrwm v0.1.3 with hover focus and installs it
under the profile's state directory. With this build, **Super+left-drag**
moves tiled windows and snaps them back into the layout on release. Drop near an edge to split beside, above, or below another tile. Drop in the middle to swap. When
windows swap places in a row or column, each keeps its original size along
that row or column. **Super+right-drag** moves the divider on the side you grab
while keeping the other dividers fixed. Windows floated with **Super+Space**
move and resize freely. Tiled windows stay within their tiles, floating
windows stack above tiles, and each display has at most one fullscreen window
above both. The build requires Rust, Git, network
access to GitHub and crates.io on the first build, and the rrwm build dependencies.
Later builds reuse the cached source and compiled dependencies. Restart River
to use the custom binary. Removing
`${XDG_STATE_HOME:-$HOME/.local/state}/arch-dotfiles/bin/rrwm-hover` restores
the packaged rrwm on the next session.
