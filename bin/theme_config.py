"""Visual settings shared by the Dotfiles Home theme editor."""
from dataclasses import dataclass
import json
import re
import tomllib


@dataclass(frozen=True)
class Field:
    key: str
    label: str
    setting: str
    default: str
    bounds: tuple | None = None
    options: dict | None = None
    role: str | None = None
    section: str | None = None
    format: str = "assignment"


# Each role can be copied to its linked fields, which can still be edited individually.
PALETTE = {
    "background": ("Background", "#151a21"),
    "surface": ("Panels and selected rows", "#202932"),
    "foreground": ("Text", "#e7edf3"),
    "muted": ("Muted text", "#a0afbd"),
    "border": ("Borders", "#333f4b"),
    "accent": ("Accent", "#80d4c4"),
    "accent_text": ("Text on accent", "#151a21"),
    "warning": ("Warning", "#eab47c"),
    "error": ("Error", "#f297a1"),
}


def tint(key, label, setting, role, section=None, format="assignment", default=None):
    return Field(key, label, setting, default or PALETTE[role][1],
                 role=role, section=section, format=format)


GROUPS = {
    "Windows and motion": ("river/rrwm.toml", [
        Field("window_gaps", "Window gaps (px)", "gaps", "6", (0, 40, 1), section="window", format="toml"),
        Field("window_border", "Focused border width (px)", "width", "4", (0, 16, 1), section="window.active", format="inline"),
        tint("window_focus", "Focused border color", "color", "accent", "window.active", "inline", "#42f5ce"),
        tint("window_resize", "Resize mode border color", "resize_color", "warning", "window.active", "inline"),
        Field("window_smart", "Single window border", "smart_borders", "false",
              options={"false": "Show", "true": "Hide"}, section="window", format="toml"),
        Field("window_animations", "Window animations", "enable", "false",
              options={"false": "Off", "true": "On"}, section="animations", format="toml"),
        Field("window_duration", "Animation duration (ms)", "duration", "150",
              (0, 1000, 10), section="animations", format="toml"),
    ]),
    "Kitty terminal": ("kitty/kitty.conf", [
        Field("kitty_font", "Font family", "font_family", "monospace"),
        Field("kitty_size", "Font size", "font_size", "11", (6, 48, 0.5)),
        Field("kitty_padding", "Window padding (px)", "window_padding_width", "10", (0, 40, 1)),
        Field("kitty_opacity", "Background opacity", "background_opacity", "1.00", (0.1, 1, 0.01)),
        Field("kitty_cursor_shape", "Cursor shape", "cursor_shape", "beam",
              options={"block": "Block", "beam": "Beam", "underline": "Underline"}),
        Field("kitty_tab_edge", "Tab bar position", "tab_bar_edge", "top",
              options={"top": "Top", "bottom": "Bottom"}),
        Field("kitty_tab_style", "Tab bar style", "tab_bar_style", "separator",
              options={name: name.capitalize() for name in ("separator", "fade", "powerline", "slant", "hidden")}),
        tint("kitty_bg", "Background", "background", "background"),
        tint("kitty_fg", "Text", "foreground", "foreground"),
        tint("kitty_cursor", "Cursor", "cursor", "accent"),
        tint("kitty_selection", "Selection background", "selection_background", "surface"),
        tint("kitty_selection_text", "Selection text", "selection_foreground", "foreground"),
        tint("kitty_active_tab", "Active tab background", "active_tab_background", "surface"),
        tint("kitty_active_text", "Active tab text", "active_tab_foreground", "accent"),
        tint("kitty_inactive_tab", "Inactive tab background", "inactive_tab_background", "background"),
        tint("kitty_inactive_text", "Inactive tab text", "inactive_tab_foreground", "muted"),
    ]),
    "Terminal ANSI colors": ("kitty/kitty.conf", [
        tint(f"kitty_ansi_{i}", label, f"color{i}", role, default=default)
        for i, (label, role, default) in enumerate((
            ("Black", "surface", "#202932"), ("Red", "error", "#f297a1"),
            ("Green", "independent", "#a9d49a"), ("Yellow", "warning", "#eab47c"),
            ("Blue", "independent", "#9dbff0"), ("Magenta", "independent", "#c7a8e6"),
            ("Cyan", "accent", "#80d4c4"), ("White", "foreground", "#e7edf3"),
            ("Bright black", "muted", "#627586"), ("Bright red", "independent", "#ffb0b9"),
            ("Bright green", "independent", "#c7e8b8"), ("Bright yellow", "independent", "#ffcf9d"),
            ("Bright blue", "independent", "#b6d3ff"), ("Bright magenta", "independent", "#dec3f5"),
            ("Bright cyan", "independent", "#a6ebdf"), ("Bright white", "independent", "#ffffff"),
        ))
    ]),
    "Fuzzel launcher": ("fuzzel/fuzzel.ini", [
        Field("fuzzel_font", "Font", "font", "monospace:size=11", section="main"),
        Field("fuzzel_width", "Width (characters)", "width", "36", (10, 100, 1), section="main"),
        Field("fuzzel_lines", "Visible results", "lines", "8", (1, 30, 1), section="main"),
        Field("fuzzel_xpad", "Horizontal padding (px)", "horizontal-pad", "14", (0, 64, 1), section="main"),
        Field("fuzzel_ypad", "Vertical padding (px)", "vertical-pad", "12", (0, 64, 1), section="main"),
        Field("fuzzel_inner", "Space below search (px)", "inner-pad", "6", (0, 64, 1), section="main"),
        Field("fuzzel_icons", "App icons", "icons-enabled", "yes",
              options={"yes": "Show", "no": "Hide"}, section="main"),
        Field("fuzzel_border_width", "Border width (px)", "width", "1", (0, 16, 1), section="border"),
        Field("fuzzel_radius", "Corner radius (px)", "radius", "8", (0, 48, 1), section="border"),
        *[tint(f"fuzzel_{key}", label, key, role, "colors", "rgba") for key, label, role in (
            ("background", "Background", "background"), ("text", "Text", "foreground"),
            ("match", "Matched text", "accent"), ("selection", "Selected row", "surface"),
            ("selection-text", "Selected text", "foreground"),
            ("selection-match", "Selected match", "accent"), ("border", "Border color", "border"),
        )],
    ]),
    "Status bar": ("bar/style.css", [
        tint(f"bar_{role}", label, f"bar_{role}", role, format="css")
        for role, label in (("background", "Background"), ("foreground", "Text"), ("surface", "Widget bubbles"),
                            ("border", "Border and hover"), ("accent", "Accent"), ("accent_text", "Text on accent"),
                            ("muted", "Muted text"))
    ]),
    "Notifications": ("mako/config", [
        Field("mako_font", "Font", "font", "sans-serif 10", section=""),
        Field("mako_border", "Border width (px)", "border-size", "1", (0, 16, 1), section=""),
        Field("mako_radius", "Corner radius (px)", "border-radius", "8", (0, 48, 1), section=""),
        Field("mako_pad", "Padding (px)", "padding", "12", (0, 64, 1), section=""),
        Field("mako_margin", "Screen margin (px)", "margin", "10", (0, 64, 1), section=""),
        tint("mako_bg", "Background", "background-color", "surface", ""),
        tint("mako_text", "Text", "text-color", "foreground", ""),
        tint("mako_outline", "Border color", "border-color", "border", ""),
        tint("mako_urgent", "Urgent border color", "border-color", "error", "urgency=high"),
    ]),
    "Lock screen": ("swaylock/config", [
        Field("lock_radius", "Indicator size (px)", "indicator-radius", "48", (12, 120, 1)),
        Field("lock_border", "Ring thickness (px)", "indicator-thickness", "4", (1, 24, 1)),
        *[tint(f"lock_{key}", label, key, role, format="bare") for key, label, role in (
            ("color", "Background", "background"), ("inside-color", "Indicator fill", "surface"),
            ("ring-color", "Indicator ring", "accent"), ("text-color", "Text", "foreground"),
            ("key-hl-color", "Typing highlight", "accent"), ("ring-wrong-color", "Wrong password", "error"),
        )],
    ]),
    "Shell prompt": ("starship.toml", [
        tint("prompt_dir", "Directory", "style", "accent", "directory", "embedded"),
        tint("prompt_git", "Git branch", "style", "muted", "git_branch", "embedded"),
        tint("prompt_status", "Git status", "style", "warning", "git_status", "embedded"),
        tint("prompt_success", "Success symbol", "success_symbol", "accent", "character", "embedded"),
        tint("prompt_error", "Error symbol", "error_symbol", "error", "character", "embedded"),
        tint("prompt_vim", "Vim mode symbol", "vimcmd_symbol", "accent", "character", "embedded"),
    ]),
    "Wallpaper and desktop": ("river/background", [
        tint("wallpaper", "Solid wallpaper color", "", "background", format="wallpaper"),
    ]),
    "Dotfiles Home": ("home/style.css", [
        tint("home_background", "Window background", "home_background", "background", format="css", default="#fafafa"),
        tint("home_foreground", "Window text", "home_foreground", "foreground", format="css", default="#202020"),
        tint("home_accent", "Button accent", "home_accent", "accent", format="css", default="#3584e4"),
        tint("home_text", "Text on accent buttons", "home_accent_text", "accent_text", format="css",
             default="#ffffff"),
        tint("home_drop", "Widget drag indicator", "home_drop_indicator", "accent", format="css"),
    ]),
}


def config_paths():
    return tuple(dict.fromkeys(path for path, _ in GROUPS.values()))


def locate(source, field, section_bounds):
    start, end = section_bounds(source, field.section)
    setting = re.escape(field.setting)
    grammar = {
        "css": rf"(?m)^@define-color[ \t]+{setting}[ \t]+(?P<value>[^;]+);",
        "inline": rf'(?m)^border[ \t]*=[ \t]*\{{[^\n]*?\b{setting}[ \t]*=[ \t]*"(?P<value>[^"]+)"',
        "wallpaper": r"\A(?P<value>[^\n]+)",
    }
    pattern = grammar.get(
        field.format, rf"(?m)^[ \t]*{setting}(?:[ \t]*=[ \t]*|[ \t]+)(?P<value>[^\n]+)"
    )
    return start, end, re.search(pattern, source[start:end])


def field_value(source, field, section_bounds):
    _, _, match = locate(source, field, section_bounds)
    if match is None:
        return field.default
    value = match["value"].strip()
    if field.format == "toml":
        return tomllib.loads(f"value = {value}")["value"]
    if field.role:
        pattern = r"#[0-9a-fA-F]{6}" if field.format not in ("bare", "rgba") else r"^[0-9a-fA-F]{6}"
        rgb = re.search(pattern, value)
        return "#" + rgb[0].lstrip("#").lower() if rgb else field.default
    return value


def set_field(source, field, value, section_bounds):
    start, end, match = locate(source, field, section_bounds)
    if field.role:
        if not re.fullmatch(r"#[0-9a-fA-F]{6}", value):
            raise ValueError(f"Choose a valid color for {field.label}.")
        if field.format == "embedded":
            if match is None:
                raise ValueError(f"Missing setting {field.setting} for {field.label}.")
            original = match["value"]
            value, count = re.subn(r"#[0-9a-fA-F]{6}", value, original, count=1)
            if not count:
                if field.setting == "style":
                    value = json.dumps(value)
                else:
                    value = re.sub(r'\([^()]*\)(?="\s*$)', lambda _: f"({value})", original, count=1)
        elif field.format in ("assignment", "bare", "rgba") and match:
            original = match["value"].strip()
            if field.format == "assignment" and re.fullmatch(r"#[0-9a-fA-F]{8}", original):
                value += original[7:]
        if field.format in ("bare", "rgba"):
            suffix = match["value"].strip()[6:8] if match else ""
            value = value[1:] + (suffix or ("ff" if field.format == "rgba" else ""))
    elif not value or "\n" in value or "\r" in value:
        raise ValueError(f"Enter a value for {field.label}.")
    if field.format == "toml":
        value = json.dumps(value)
    if match:
        first, last = match.span("value")
        return source[:start + first] + value + source[start + last:]
    if field.format == "wallpaper":
        return value + "\n" + (source.partition("\n")[2] or "\n")
    if field.format == "inline":
        if field.setting == "resize_color":
            return re.sub(r"(?m)^(border[ \t]*=[ \t]*\{[^\n]*?)[ \t]*\}",
                          lambda m: f'{m[1]}, resize_color = "{value}" }}',
                          source, count=1)
        raise ValueError(f"Missing focused border setting {field.setting}.")
    separator = " " if field.section is None and field.format == "assignment" else "="
    if field.key.startswith("kitty_"):
        include = re.search(r"(?m)^(?:globinclude|include)[ \t]", source)
        end = include.start() if include else end
    return source[:end].rstrip("\n") + f"\n{field.setting}{separator}{value}\n\n" + source[end:]
