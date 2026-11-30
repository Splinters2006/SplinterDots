# Arch dotfiles

A standalone Arch desktop profile with River, rrwm tiling, Zsh,
Kitty, Fuzzel, Mako, and Swaylock. River uses a solid background and disables
rrwm animations by default. The profile includes a compact GTK panel.

## Install on Arch

After booting your installed Arch system, sign in as a regular user with
`sudo` access and an internet connection. Install Git if you need it to fetch
the checkout.

```sh
sudo pacman -Syu --needed git
git clone https://github.com/Splinters2006/SplinterDots.git ~/SplinterDots
cd ~/SplinterDots
./install
```

The installer installs the desktop, shell, and build dependencies from Arch’s
repositories. It builds River with drag opacity, the matching rrwm, and the
input helper, configures PipeWire and Bluetooth, clears software radio blocks,
and enables NetworkManager for the next boot if
there is no other network service in use. A preexisting River config or
launcher at one of the install paths is reported before package installation.
Keep the checkout in place because the profile reads its settings from it.
Run `./install` again after pulling updates that change the window manager.

The installer configures greetd with tuigreet and enables it for the next boot
when greetd is the only configured display manager. Sign in with the account
that ran the installer to start SplinterDots. The installer keeps a numbered
backup in `/etc/greetd` when it replaces an existing greetd configuration.

To start SplinterDots manually from a TTY, run
`~/.local/bin/splinterdots desktop`. Use **Super+Shift+Escape** to end the
session. Kitty opens at startup.
From the checkout, `./bin/profile shell` opens the configured Zsh shell and
`./bin/profile terminal` launches Kitty with the profile settings.

The installer sets up yay and uses it to install Zen Browser, Spotify, Vesktop,
and Overskride from the Arch User Repository. It reuses any of those commands
already on your PATH. Follow yay's prompts to review the packages and import
signing keys when prompted. Use Super+B for Zen Browser, Super+S for Spotify,
Super+D for Vesktop, and the panel's Bluetooth button for Overskride. The
legacy Bluetooth call-mode helper is optional.

The launcher uses its own XDG config directory under
`~/.local/state/arch-dotfiles/desktop-config` by default. Applications launched
there inherit that directory and may show fresh settings. rrwm reads a fixed
path, so the launcher adds a symlink at `~/.config/river/rrwm.toml` and preserves
any file already at that path. Zsh history lives
under `~/.local/state/arch-dotfiles/zsh` by default.

## Bar

The panel shows the active app, clock, volume, and battery with symbolic icons. The Clock shows time only. Add the Date widget to display the date separately.
Scroll over speaker, microphone, or brightness to adjust it. Click speaker or microphone to toggle mute. Click brightness for a slider. The network widget shows the connection name and opens `nmtui` in Kitty. Battery appears when available. **Apps** opens Fuzzel and **Settings** opens
Dotfiles Home. The Bluetooth button opens Overskride or Blueman. The panel is enabled by default and launches from the River startup script.

You can start the panel manually from a River terminal with `./bin/profile bar`. In **Dotfiles Home → Status bar**, add widgets to the left, center, or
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
Choose **Theming** for visual settings, or open a card for wallpaper, the bar,
keyboard layout, mouse and touchpad, or notification behavior. **Keybinds**
lets you add, edit, or remove keyboard, mouse, and resize-mode bindings, and
**Advanced** opens the profile’s configuration files for direct editing.
Put pictures in `wallpapers/` or use **Import picture** in the Background page. The page shows thumbnails and previews the selected picture before you save. The app needs `python-gobject` and `gtk4`.

Use **Save changes** to apply a page’s edits. The page tells you whether to
reopen an app, reload rrwm, or sign out and back in. **Undo last save** is
available on that page while Dotfiles Home stays open. **Super+Shift+W**
opens the rrwm TOML directly in your terminal editor.

In **Theming**, choose shared colors and click **Copy palette to all components**.
Open a component to adjust its colors or layout before choosing **Save changes**.
The page covers River window borders, gaps and animations, Kitty’s fonts, tabs,
and ANSI colors, Fuzzel’s size and spacing, and the bar, notifications, lock
screen, prompt, solid wallpaper, and Dotfiles Home. The profile starts with
its existing appearance. Applying a shared palette is optional.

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
| Alt+Tab | Focus the next window in screen order and transfer fullscreen if active |
| Super+left drag / Super+right drag | Move and snap / resize in place (custom rrwm build) |
| Laptop keys | Speaker and mic mute, volume, display and keyboard backlight, and media controls |

The Workspaces widget highlights the current workspace and lets you click any of the five slots. rrwm has no documented equivalent for
Hyprland's pin action on Super+Shift+T, or for its per-binding lock and
repeat flags on the laptop keys.

## Hover focus and window dragging

`./bin/build-rrwm-hover` builds rrwm v0.1.3 with hover focus and installs it
under the profile's state directory. With this build, **Super+left-drag**
moves tiled windows and snaps them back into the layout on release. Drop on
another tile's top or bottom edge to stack the windows, or its left or right
edge to put them side by side. For a pair sharing a split, this keeps the
neighboring tiles in place. Drop in the middle to swap. When windows swap
places in a row or column, each keeps its original size along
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

With three tiled windows, drop at the screen's top or bottom edge to make a
vertical stack, or at its left or right edge to make a horizontal row. The
dragged window goes at the chosen end. A corner drop puts the dragged window
in that corner, stacks another window above or below it, and gives the
opposite side to a full-height tile.

For a straight stack or row of three or more tiles, dropping a window at a
perpendicular screen edge gives it that half of the screen. The other tiles
keep their order and orientation in the opposite half.

## Drag opacity

The optional SplinterDots build of River 0.5.2 makes a dragged window 50%
opaque and restores it when dropped. The packaged River uses regular opaque
dragging. A fresh `./install` builds the opacity version automatically.
Use `./install --skip-drag-opacity` to skip the compositor build.

To rebuild just the compositor and rrwm on an existing setup, run:

```sh
./bin/build-river-opacity
```

The build can also take a path to an unmodified River 0.5.2 source tree.
The builder uses Zig 0.17.1. It verifies and installs the official download
under `~/.local/opt` when needed. Set `ZIG=/path/to/zig` to use an existing
copy of that version. The script builds and installs
the matching rrwm and River into the profile's state directory. After it
succeeds, restart the profile. To start a session with the packaged River,
run `SPLINTERDOTS_STOCK_RIVER=1 ./bin/profile desktop` from a TTY.
