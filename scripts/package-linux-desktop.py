#!/usr/bin/env python3
"""Repackage a verified official Linux archive as a DEB and a Type 2 AppImage."""
import argparse
import hashlib
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import tarfile
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[1]
FILES = ROOT / "deploy/linux"
NAME = "io.github.infinifar.Wakey"
# CPython install_only_stripped and the official static AppImage Type 2 runtimes.
TARGETS = {
    "amd64": ("x86_64", 62, "2.28",
              "482ab7e324d42b0701f9ae88a8a86e9591b84a9a89d69e91d760796474609aad",
              "617aa77314d57c8b8e4fae9c3f0b35af7b30d5529cb69e98f64f92510ed98a46"),
    "arm64": ("aarch64", 183, "2.39",
              "377068f63325422b75679c9c1b3f9a73d5630ea545b289cfe4bc6b969dfd1c20",
              "9a72a744d221576c9347ec074243acc5c3c7568896b12714e0e82e9f0bf47900"),
}


def run(*args):
    subprocess.run(args, check=True)


def fetch(url, dest, expected):
    run("curl", "--proto", "=https", "-fsSL", "--retry", "4", "-o", dest, url)
    with dest.open("rb") as f:
        if hashlib.file_digest(f, "sha256").hexdigest() != expected:
            raise ValueError(f"Unexpected digest for {dest.name}")


def check_cpu(file, machine):
    with file.open("rb") as f:
        header = f.read(20)
    if header[:6] != b"\x7fELF\x02\x01" or int.from_bytes(header[18:20], "little") != machine:
        raise ValueError(f"Unexpected CPU or ELF format in {file}")


def install(source, destination, mode=0o644):
    destination.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, destination)
    destination.chmod(mode)


def runtime(work, prefix, arch):
    cpu, machine, _, digest, _ = TARGETS[arch]
    name = f"cpython-3.12.16%2B20261215-{cpu}-unknown-linux-gnu-install_only_stripped.tar.gz"
    fetch("https://github.com/astral-sh/python-build-standalone/releases/download/20261215/" + name,
          work / "python.tar.gz", digest)
    prefix.mkdir(parents=True)
    with tarfile.open(work / "python.tar.gz") as archive:
        archive.extractall(prefix, filter="data")
    python = prefix / "python/bin/python3"
    check_cpu(python, machine)
    run(python, "-I", "-m", "pip", "install", "--disable-pip-version-check", "--no-cache-dir",
        "--no-compile", "--only-binary=:all:", "--require-hashes", "--no-deps",
        "-r", FILES / "requirements.txt")
    # Do not distribute build-machine staging paths or a private package manager.
    for tool in (prefix / "python/bin").iterdir():
        if tool.is_file():
            with tool.open("rb") as binary:
                if binary.read(2) == b"#!":
                    tool.unlink()
    site = prefix / "python/lib/python3.12/site-packages"
    for entry in site.glob("pip*"):
        if entry.is_dir():
            shutil.rmtree(entry)
    for cache in list(prefix.rglob("__pycache__")):
        shutil.rmtree(cache)


def stage(work, root, archive, arch):
    with tarfile.open(archive) as src:
        src.extractall(work, filter="data")
    src = work / f"wakey-linux-{arch}"
    share = root / "usr/share/wakey"
    for name in ("wakey-agent", "wakey-bridge"):
        check_cpu(src / "bin" / name, TARGETS[arch][1])
        install(src / "bin" / name, root / "usr/bin" / name, 0o755)
    for pattern in ("*.py", "*.qml"):
        for path in (src / "panel").glob(pattern):
            install(path, share / path.name)
    shutil.copytree(src / "assets/res", share / "res")
    install(src / "assets/launcher.png", share / "launcher.png")
    install(src / "assets/launcher.png", root / f"usr/share/icons/hicolor/512x512/apps/{NAME}.png")
    install(src / f"{NAME}.desktop", root / f"usr/share/applications/{NAME}.desktop")
    install(src / "LICENSE", root / "usr/share/doc/wakey/copyright")
    install(FILES / "launcher.py", share / "launcher.py")
    runtime(work, root / "usr/lib/wakey", arch)
    return src


def deb(root, src, out, version, arch):
    install(FILES / "deb/wakey-panel", root / "usr/bin/wakey-panel", 0o755)
    unit = root / "usr/lib/systemd/user/wakey.service"
    unit.parent.mkdir(parents=True)
    unit.write_text((src / "assets/wakey.service").read_text().replace("%h/.local/bin/", "/usr/bin/"))
    control = root / "DEBIAN/control"
    control.parent.mkdir()
    size = sum(p.stat().st_size for p in root.rglob("*") if p.is_file()) // 1024
    control.write_text((FILES / "deb/control").read_text().format(
        version=version, arch=arch, glibc=TARGETS[arch][2], size=size))
    run("dpkg-deb", "--root-owner-group", "-Zxz", "-z4", "--build", root,
        out / f"wakey_{version}-1_{arch}.deb")
    # The portable launcher owns its bridge and does not install a unit.
    control.unlink()
    control.parent.rmdir()
    unit.unlink()
    (root / "usr/bin/wakey-panel").unlink()


def appimage(work, root, out, version, arch):
    cpu, machine, _, _, digest = TARGETS[arch]
    stub = work / "runtime"
    fetch(f"https://github.com/AppImage/type2-runtime/releases/download/continuous/runtime-{cpu}", stub, digest)
    check_cpu(stub, machine)
    if stub.read_bytes()[8:11] != b"AI\x02":
        raise ValueError("Not a type 2 AppImage runtime")
    install(FILES / "appimage/AppRun", root / "AppRun", 0o755)
    desktop = (root / f"usr/share/applications/{NAME}.desktop").read_text()
    (root / f"{NAME}.desktop").write_text(desktop.replace("Exec=wakey-panel", "Exec=AppRun"))
    install(root / "usr/share/wakey/launcher.png", root / f"{NAME}.png")
    (root / ".DirIcon").symlink_to(f"{NAME}.png")
    fs = work / "payload.squashfs"
    run("mksquashfs", root, fs, "-noappend", "-all-root", "-comp", "zstd", "-no-progress")
    output = out / f"Wakey-{version}-{cpu}.AppImage"
    with output.open("wb") as dest:
        for file in (stub, fs):
            with file.open("rb") as source:
                shutil.copyfileobj(source, dest)
    output.chmod(0o755)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("arch", choices=TARGETS)
    parser.add_argument("version")
    parser.add_argument("archive", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    if not re.fullmatch(r"\d+\.\d+\.\d+", args.version):
        parser.error("Expected major.minor.patch")
    if platform.machine() != TARGETS[args.arch][0]:
        parser.error("Run on a matching native Linux host")
    os.umask(0o022)
    args.output.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="wakey-desktop-") as temp:
        work = Path(temp)
        root = work / "AppDir"
        src = stage(work, root, args.archive, args.arch)
        deb(root, src, args.output, args.version, args.arch)
        appimage(work, root, args.output, args.version, args.arch)


if __name__ == "__main__":
    main()
