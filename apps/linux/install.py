#!/usr/bin/env python3
"""Install the local Linux panel and user unit, without starting either service."""
import argparse
import os
from pathlib import Path
import secrets
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
BUNDLED = (HERE / "assets").is_dir()
RES = HERE / "assets/res" if BUNDLED else ROOT / "apps/android/app/src/main/res"
LOGO = HERE / "assets/launcher.png" if BUNDLED else ROOT / "docs/images/launcher.png"
UNIT = HERE / "assets/wakey.service" if BUNDLED else ROOT / "deploy/desktop/wakey.service"


def install(src, dst, mode=0o644):
    dst.parent.mkdir(parents=True, exist_ok=True)
    # Replace the directory entry atomically even while the program is running.
    with tempfile.TemporaryDirectory(dir=dst.parent) as staging:
        ready = Path(staging) / dst.name
        shutil.copyfile(src, ready)
        ready.chmod(mode)
        os.replace(ready, dst)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin-dir", type=Path, default=HERE / "bin" if BUNDLED else ROOT / "target/release")
    args = parser.parse_args()
    if os.getuid() == 0:
        sys.exit("Run as the desktop user, without sudo.")
    import PySide6.QtQuickControls2  # noqa: F401
    if not (args.bin_dir / "wakey-bridge").is_file():
        sys.exit("Build wakey-bridge or supply --bin-dir with native binaries.")
    home = Path.home()
    prefix = home / ".local"
    share = prefix / "share/wakey"
    config = home / ".config/wakey"
    config.mkdir(parents=True, mode=0o700, exist_ok=True)
    token = config / "bridge.token"
    if not token.exists():
        with os.fdopen(os.open(token, os.O_CREAT | os.O_WRONLY | os.O_EXCL, 0o600), "w") as stream:
            stream.write(secrets.token_hex(32) + "\n")
    for binary in ["wakey-bridge", "wakey-agent"]:
        src = args.bin_dir / binary
        if src.is_file():
            install(src, prefix / "bin" / binary, 0o755)
    for src in (HERE / "panel").iterdir():
        if src.suffix in (".py", ".qml"):
            install(src, share / src.name)
    for src in RES.glob("values*/strings.xml"):
        install(src, share / "res" / src.parent.name / "strings.xml")
    install(LOGO, share / "launcher.png")
    install(share / "launcher.png", prefix / "share/icons/hicolor/512x512/apps/io.github.infinifar.Wakey.png")
    install(HERE / "wakey-panel", prefix / "bin/wakey-panel", 0o755)
    install(HERE / "io.github.infinifar.Wakey.desktop",
            prefix / "share/applications/io.github.infinifar.Wakey.desktop")
    install(UNIT, home / ".config/systemd/user/wakey.service")
    if os.getenv("XDG_RUNTIME_DIR") and shutil.which("systemctl"):
        subprocess.run(["systemctl", "--user", "daemon-reload"], check=False)
    print("Installed Wakey. Launch wakey-panel to add devices and start the bridge.")


if __name__ == "__main__":
    main()
