"""Read Omarchy 4.6 data files. Theme content is never evaluated as code."""
from pathlib import Path
import os
import re
import subprocess
import tomllib

DEFAULT = {
    "background": "#1a1b26", "dark_background": "#13141c", "lighter_background": "#24283b",
    "foreground": "#a9b1d6", "bright_foreground": "#c0caf5", "accent": "#7aa2f7",
    "muted": "#414868", "selection": "#292e42", "green": "#9ece6a", "red": "#f7768e",
}


def current():
    state = os.getenv("XDG_STATE_HOME") or Path.home() / ".local/state"
    return Path(state) / "omarchy/current"


def palette():
    root = current()
    try:
        with (root / "theme/colors.toml").open("rb") as stream:
            theme = tomllib.load(stream)
        data = DEFAULT.copy()
        for key in data:
            value = theme.get(key)
            if isinstance(value, str) and re.fullmatch("#[0-9a-fA-F]{6}", value):
                data[key] = value
        name = root / "theme.name"
        data["name"] = name.read_text().strip()[:50] if name.is_file() else "Omarchy"
        return data
    except (OSError, ValueError):
        return {**DEFAULT, "name": "Tokyo Night"}


def monospace():
    try:
        family = subprocess.check_output(["fc-match", "monospace", "-f", "%{family}"],
                                         text=True, timeout=1).split(",")[0]
        return family.strip() or "monospace"
    except (OSError, subprocess.SubprocessError):
        return "monospace"
