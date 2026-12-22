"""Build one native fnOS FPK from a static Rust bridge and the fnpack 1.3.4 CLI."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "deploy/fnos"
TARGETS = {"amd64": ("x86", 62), "arm64": ("arm", 183)}


def build(args):
    platform, machine = TARGETS[args.arch]
    with args.binary.open("rb") as f:
        header = f.read(20)
    if header[:6] != b"\x7fELF\x02\x01" or int.from_bytes(header[18:20], "little") != machine:
        raise SystemExit(f"Expected a Linux {args.arch} executable")
    version = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]["package"]["version"]
    name = f"wakey-fnos-{args.arch}-{version}"
    flags = []
    if args.nosign:
        name += "-unsigned"
        flags = ["--nosign"]
    elif args.key:
        flags = ["--key", str(args.key.resolve()), "--cert", str(args.cert.resolve())]

    with tempfile.TemporaryDirectory(prefix="wakey-fnos-") as work:
        package = Path(work) / "wakey"
        for d in ("app", "config", "wizard", "cmd"):
            (package / d).mkdir(parents=True)
        for relative in ("app/configure", "config/resource", "config/privilege", "wizard/install"):
            shutil.copyfile(SOURCE / relative, package / relative)
        for script in (SOURCE / "cmd").iterdir():
            if script.name.startswith("."):
                continue
            subprocess.run(["bash", "-n", script], check=True)
            destination = package / "cmd" / script.name
            shutil.copyfile(script, destination)
            destination.chmod(0o755)
        binary = package / "app/wakey-bridge"
        shutil.copyfile(args.binary, binary)
        binary.chmod(0o755)
        manifest = (SOURCE / "manifest").read_text()
        (package / "manifest").write_text(manifest.replace("@VERSION@", version).replace("@PLATFORM@", platform))
        # Keep both wizards in sync, allowing an unchanged token on reconfiguration.
        wizard = json.loads((package / "wizard/install").read_text())
        token = next(item for item in wizard[0]["items"] if item.get("field") == "wizard_token")
        token["label"] = "桥接令牌（留空沿用原令牌）"
        del token["rules"]
        (package / "wizard/config").write_text(json.dumps(wizard, ensure_ascii=False, indent=2))
        for size, filename in [(64, "ICON.PNG"), (256, "ICON_256.PNG")]:
            subprocess.run([shutil.which("magick") or "convert", ROOT / "docs/images/launcher.png",
                            "-resize", f"{size}x{size}", "-strip", package / filename], check=True)
        subprocess.run([args.fnpack, "build", *flags], cwd=package, check=True)
        output = args.output / (name + ".fpk")
        args.output.mkdir(parents=True, exist_ok=True)
        fpk, = package.glob("*.fpk")
        shutil.copyfile(fpk, output)
        print(output)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("arch", choices=TARGETS)
    parser.add_argument("binary", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--fnpack", default="fnpack", type=shutil.which)
    parser.add_argument("--nosign", action="store_true", help="Local testing without a developer certificate")
    parser.add_argument("--key", type=Path)
    parser.add_argument("--cert", type=Path)
    args = parser.parse_args()
    if not args.fnpack:
        parser.error("Install fnpack or supply --fnpack /path/to/fnpack")
    if bool(args.key) != bool(args.cert) or (args.key and args.nosign):
        parser.error("Use --key with --cert, or --nosign for local testing")
    args.fnpack = str(Path(args.fnpack).resolve())
    # Package code must be readable by the dedicated service account.
    os.umask(0o022)
    build(args)
