"""Pointer settings shared by Dotfiles Home and the River session."""
from pathlib import Path
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[1]
CONFIG = ROOT / "config/river"
POINTER_DEFAULTS = {
    "mouse_speed": 0.0,
    "mouse_scroll": False,
    "mouse_accel": False,
    "touchpad_speed": 0.0,
    "touchpad_scroll": True,
    "cursor_size": 24,
}


def parse_pointer_settings(source, legacy_scroll=""):
    data = tomllib.loads(source)
    settings = POINTER_DEFAULTS | {"touchpad_scroll": legacy_scroll.strip() != "disabled"}
    settings.update({key: data[key] for key in settings if key in data})
    for key in ("mouse_speed", "touchpad_speed"):
        value = settings[key]
        if type(value) not in (int, float) or not -1 <= value <= 1:
            raise ValueError(f"{key} must be between -1 and 1.")
    for key in ("mouse_scroll", "mouse_accel", "touchpad_scroll"):
        if type(settings[key]) is not bool:
            raise ValueError(f"{key} must be true or false.")
    size = settings["cursor_size"]
    if type(size) is not int or not 16 <= size <= 64:
        raise ValueError("Pointer size must be between 16 and 64 pixels.")
    return settings


def get_settings():
    def read(name):
        file = CONFIG / name
        return file.read_text() if file.exists() else ""
    return parse_pointer_settings(read("input.toml"), read("natural-scroll"))


def input_arguments(settings, env):
    enabled = lambda value: "enabled" if value else "disabled"
    return [
        env.get("RIVER_NATURAL_SCROLL") or enabled(settings["touchpad_scroll"]),
        env.get("RIVER_MOUSE_ACCEL") or ("mouse-adaptive" if settings["mouse_accel"] else "mouse-flat"),
        f"mouse-scroll={enabled(settings['mouse_scroll'])}",
        f"mouse-speed={settings['mouse_speed']}",
        f"touchpad-speed={settings['touchpad_speed']}",
    ]


if __name__ == "__main__":
    try:
        print(get_settings()["cursor_size"])
    except (OSError, ValueError) as error:
        print(f"Could not read pointer size: {error}", file=sys.stderr)
        raise SystemExit(1) from error
