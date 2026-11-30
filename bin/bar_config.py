"""Shared configuration for the River panel and Dotfiles Home."""
import tomllib

ZONES = {"left": "Left", "center": "Center", "right": "Right"}
WIDGETS = {
    "apps": "App launcher",
    "active_app": "Active app",
    "clock": "Clock",
    "date": "Date",
    "volume": "Speaker volume",
    "microphone": "Microphone mute",
    "battery": "Battery",
    "brightness": "Screen brightness",
    "bluetooth": "Bluetooth",
    "network": "Network interface",
    "cpu": "CPU usage",
    "memory": "Memory usage",
    "storage": "Home disk space",
    "uptime": "Uptime",
    "terminal": "Open terminal",
    "files": "Open files",
    "browser": "Open browser",
    "screenshot": "Take a screenshot",
    "lock": "Lock screen",
    "settings": "Dotfiles Home",
}
DEFAULT_LAYOUT = {
    "left": ["apps", "active_app"],
    "center": ["clock"],
    "right": ["volume", "battery", "bluetooth", "settings"],
}
DEFAULTS = {
    "enabled": True,
    "position": "top",
    "height": 34,
    "spacing": 6,
    "icon_size": 16,
    "clock_format": "%a %d %b  %H:%M",
}


def parse_settings(source):
    data = tomllib.loads(source)
    settings = DEFAULTS | {key: data[key] for key in DEFAULTS if key in data}
    if type(settings["enabled"]) is not bool:
        raise ValueError("The bar’s enabled setting must be true or false.")
    if settings["position"] not in ("top", "bottom"):
        raise ValueError("Bar position must be top or bottom.")
    for key, low, high in (("height", 30, 96), ("spacing", 0, 24), ("icon_size", 12, 32)):
        value = settings[key]
        if type(value) is not int or not low <= value <= high:
            raise ValueError(f"Bar {key} must be between {low} and {high}.")
    if not isinstance(settings["clock_format"], str):
        raise ValueError("Keep a clock format for the bar.")

    placed = set()
    uses_layout = any(zone in data for zone in ZONES)
    for zone in ZONES:
        widgets = data.get(zone, []) if uses_layout else [
            widget for widget in DEFAULT_LAYOUT[zone] if data.get(f"show_{widget}", True)
        ]
        if not isinstance(widgets, list):
            raise ValueError(f"Bar {zone} must be a list of widgets.")
        for widget in widgets:
            if not isinstance(widget, str) or widget not in WIDGETS:
                raise ValueError(f"Unknown bar widget: {widget!r}.")
            if widget in placed:
                raise ValueError(f"{WIDGETS[widget]} is already placed on the bar.")
            placed.add(widget)
        settings[zone] = widgets
    return settings
