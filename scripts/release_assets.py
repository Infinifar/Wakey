"""Build and verify an offline distribution. Never mutates GitHub or signing keys."""
import argparse
import hashlib
import io
import json
import os
from pathlib import Path
import plistlib
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[1]
ANDROID = "apps/android/app/build.gradle.kts"
APK_SIGNER = "68014ff749ec4b796a2522a358ddc71fe787ce1c500053a4df2663dc600b1cbe"
FNOS_SIGNER = "cfabbca550dbcbeea9a2576f9ede84d67a1e7fae9b8a76919eed6a76e9a4f662"
ROUTERS = ("aarch64_generic", "aarch64_cortex-a53", "aarch64_cortex-a72", "aarch64_cortex-a76", "x86_64")


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def output(*cmd):
    return subprocess.check_output(cmd, cwd=ROOT, text=True).strip()


def code(gradle):
    return int(re.search(r"(?m)^\s*versionCode\s*=\s*(\d+)\s*$", gradle)[1])


def version(previous=None):
    v = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]["package"]["version"]
    require(re.fullmatch(r"\d+\.\d+\.\d+", v), "Expected a stable x.y.z version")
    gradle = (ROOT / ANDROID).read_text()
    values = {
        ANDROID: re.search(r'versionName\s*=\s*"([^"]+)"', gradle)[1],
        "macOS": plistlib.loads((ROOT / "apps/macos/Info.plist").read_bytes())["CFBundleShortVersionString"],
        "fnOS": re.search(r"(?m)^version=(.+)$", (ROOT / "deploy/fnos/manifest").read_text())[1],
        "OpenWrt": re.search(r"(?m)^PKG_VERSION:=(.+)$", (ROOT / "deploy/openwrt/wakey/Makefile").read_text())[1],
    }
    for manifest in ("apps/macos/native/Cargo.toml", "apps/windows/Cargo.toml"):
        values[manifest] = tomllib.loads((ROOT / manifest).read_text())["package"]["version"]
    for name, value in values.items():
        require(value == v, f"Version mismatch in {name}: {value} != {v}")
    if previous:
        require(re.fullmatch(r"v\d+\.\d+\.\d+", previous), "Unexpected release tag")
        old = output("git", "show", f"refs/tags/{previous}:{ANDROID}")
        require(code(gradle) > code(old), f"Android versionCode must increase from {previous}")
    return v, code(gradle)


def inventory(v):
    files = {f"Wakey-{v}-release.apk": "", f"wakey-desktop-bin-{v}-1.src.tar.gz": "linux"}
    for arch, cpu, desktop in (("amd64", "x86_64", "x64"), ("arm64", "aarch64", "arm64")):
        files.update({
            f"wakey-linux-{arch}.tar.gz": "linux",
            f"Wakey-{v}-{cpu}.AppImage": "linux",
            f"wakey_{v}-1_{arch}.deb": "linux",
            f"wakey-desktop-bin-{v}-1-{cpu}.pkg.tar.zst": "linux",
            f"Wakey-{v}-docker-linux-{arch}.tar.gz": "docker",
            f"wakey-fnos-{arch}-{v}.fpk": "deploy/fnos",
            f"Wakey-macOS-{desktop}.zip": "macos",
            f"wakey-macos-{desktop}.tar.gz": "macos",
            f"Wakey-Windows-{desktop}.exe": f"windows/{desktop}",
            f"Wakey-Windows-{desktop}-Setup.exe": f"windows/{desktop}",
        })
    for cpu in ROUTERS:
        files[f"wakey_{v}-r1_{cpu}.ipk"] = "openwrt"
    return files


def groups(v):
    return {f"Wakey-Linux-{v}-SHA256SUMS": "linux", f"wakey-fnos-v{v}-SHA256SUMS": "deploy/fnos"}


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def hashes(text):
    result = {}
    for line in text.splitlines():
        match = re.fullmatch(r"([a-f0-9]{64})  (?:\./)?(.+)", line)
        require(match and match[2] not in result, "Malformed or duplicate checksum")
        result[match[2]] = match[1]
    return result


def write_sums(path, entries):
    path.write_text("".join(f"{entries[n]}  {n}\n" for n in sorted(entries)))


def assemble(collected, dest):
    v, _ = version()
    files = inventory(v)
    dest.mkdir(exist_ok=False)
    for name in files:
        src = collected / name
        require(src.is_file() and not src.is_symlink(), f"Missing artifact {name}")
        shutil.copyfile(src, dest / name)
    for name, group in groups(v).items():
        write_sums(dest / name, {n: digest(dest / n) for n, folder in files.items() if folder == group})
    with tempfile.TemporaryDirectory() as work:
        bundle = Path(work) / f"Wakey-{v}"
        bundle.mkdir()
        for name, folder in files.items():
            if folder == "linux" and not name.startswith("wakey-linux-"):
                continue
            (bundle / folder).mkdir(exist_ok=True, parents=True)
            shutil.copyfile(dest / name, bundle / folder / name)
        for path in ("README.md", "README.en.md", "LICENSE", "devices.example.json", "compose.yaml",
                     "deploy/desktop/agent.example.json", "deploy/desktop/wakey.service",
                     "deploy/docker/Caddyfile*", "deploy/docker/mcp.example.json", "deploy/openwrt/README*.md",
                     "deploy/fnos/README*.md", "docs/**/*"):
            for src in ROOT.glob(path):
                if src.is_file() and not src.is_symlink():
                    target = bundle / src.relative_to(ROOT)
                    target.parent.mkdir(exist_ok=True, parents=True)
                    shutil.copyfile(src, target)
        (bundle / "COMMIT").write_text(output("git", "rev-parse", "HEAD") + "\n")
        output("git", "archive", "--format=zip", "--prefix=Wakey/",
               f"--output={bundle}/Wakey-{v}-source.zip", "HEAD")
        write_sums(bundle / "SHA256SUMS", {p.relative_to(bundle).as_posix(): digest(p)
                                            for p in bundle.rglob("*") if p.is_file()})
        shutil.make_archive(str(dest / bundle.name), "zip", work, bundle.name)
    write_sums(dest / "SHA256SUMS", {p.name: digest(p) for p in dest.iterdir()})


def check_elf(header, arm):
    require(header[:6] == b"\x7fELF\x02\x01" and int.from_bytes(header[18:20], "little") ==
            (183 if arm else 62), "Wrong Linux binary architecture")


def verify_android(path, v, build):
    tools = Path(os.environ["ANDROID_HOME"]) / "build-tools/36.0.0"
    result = output(tools / "apksigner", "verify", "--verbose", "--print-certs", path)
    require(f"Signer #1 certificate SHA-256 digest: {APK_SIGNER}" in result.splitlines()
            and "Number of signers: 1" in result.splitlines(), "Unexpected Android signer")
    output(tools / "zipalign", "-c", "-P", "16", "4", path)
    meta = output(tools / "aapt", "dump", "badging", path)
    require(f"package: name='io.github.infinifar.wakey' versionCode='{build}' versionName='{v}'" in meta
            and "application-debuggable" not in meta, "Unexpected APK identity or build type")


def verify_fpk(path, v, arm):
    from cryptography import x509
    from cryptography.hazmat.primitives import hashes as crypto
    with tarfile.open(path) as pkg:
        cert = pkg.extractfile("META-INF/developer.crt").read()
        signer = x509.load_pem_x509_certificate(cert).fingerprint(crypto.SHA256()).hex()
        require(signer == FNOS_SIGNER, "Unexpected fnOS signer")
        meta = dict(re.findall(r"(?m)^(\w+)\s*=\s*(.*?)\s*$", pkg.extractfile("manifest").read().decode()))
        require(meta["version"] == v and meta["appname"] == "wakey"
                and meta["platform"] == ("arm" if arm else "x86"), "Bad FPK manifest")
        with tarfile.open(fileobj=io.BytesIO(pkg.extractfile("app.tgz").read())) as app:
            check_elf(app.extractfile("wakey-bridge").read(20), arm)
    with tempfile.NamedTemporaryFile() as pem:
        pem.write(cert)
        pem.flush()
        output(sys.executable, "scripts/verify-fnos.py", path, "--cert", pem.name)


def verify_platforms(folder, v, build):
    verify_android(folder / f"Wakey-{v}-release.apk", v, build)
    for arch, cpu, desktop in (("amd64", "x86_64", "x64"), ("arm64", "aarch64", "arm64")):
        arm = arch == "arm64"
        verify_fpk(folder / f"wakey-fnos-{arch}-{v}.fpk", v, arm)
        for suffix in ("", "-Setup"):
            pe = (folder / f"Wakey-Windows-{desktop}{suffix}.exe").read_bytes()
            start = int.from_bytes(pe[60:64], "little")
            require(pe[:2] == b"MZ" and pe[start:start+4] == b"PE\0\0" and
                    int.from_bytes(pe[start+4:start+6], "little") == (0xaa64 if arm else 0x8664)
                    and pe[start+92:start+94] == b"\x02\x00", "Wrong Windows PE")
        magic = bytes.fromhex("cffaedfe0c000001" if arm else "cffaedfe07000001")
        with zipfile.ZipFile(folder / f"Wakey-macOS-{desktop}.zip") as app:
            require(app.testzip() is None and app.read("Wakey.app/Contents/MacOS/Wakey").startswith(magic)
                    and plistlib.loads(app.read("Wakey.app/Contents/Info.plist"))["CFBundleShortVersionString"] == v,
                    "Wrong macOS app")
        with tarfile.open(folder / f"wakey-macos-{desktop}.tar.gz") as mac, \
             tarfile.open(folder / f"wakey-linux-{arch}.tar.gz") as linux:
            for name in ("wakey-bridge", "wakey-agent"):
                require(mac.extractfile(name).read(8) == magic, "Wrong macOS CLI")
                check_elf(linux.extractfile(f"wakey-linux-{arch}/bin/{name}").read(20), arm)
        with tarfile.open(folder / f"Wakey-{v}-docker-linux-{arch}.tar.gz") as docker:
            entry, = json.load(docker.extractfile("manifest.json"))
            config = json.load(docker.extractfile(entry["Config"]))
            require(config["architecture"] == arch and config["os"] == "linux" and
                    f"wakey:{v}-{arch}" in entry["RepoTags"], "Wrong Docker image")
        with (folder / f"Wakey-{v}-{cpu}.AppImage").open("rb") as image:
            check_elf(image.read(20), arm)
        deb = folder / f"wakey_{v}-1_{arch}.deb"
        require(output("dpkg-deb", "-f", deb, "Architecture") == arch and
                output("dpkg-deb", "-f", deb, "Version") == f"{v}-1", "Wrong DEB")
        info = output("tar", "--zstd", "-xOf", folder / f"wakey-desktop-bin-{v}-1-{cpu}.pkg.tar.zst", ".PKGINFO")
        require(f"arch = {cpu}" in info.splitlines() and f"pkgver = {v}-1" in info.splitlines(), "Wrong Arch package")
    with tarfile.open(folder / f"wakey-desktop-bin-{v}-1.src.tar.gz") as aur:
        src = aur.extractfile("wakey-desktop-bin/.SRCINFO").read().decode()
        for arch in ("amd64", "arm64"):
            require(digest(folder / f"wakey-linux-{arch}.tar.gz") in src, "AUR checksum mismatch")
    for cpu in ROUTERS:
        with tarfile.open(folder / f"wakey_{v}-r1_{cpu}.ipk") as ipk:
            with tarfile.open(fileobj=io.BytesIO(ipk.extractfile("./data.tar.gz").read())) as data:
                check_elf(data.extractfile("./usr/bin/wakey-bridge").read(20), cpu != "x86_64")


def verify(folder, source):
    v, build = version()
    files = inventory(v)
    bundle = f"Wakey-{v}"
    expected = set(files) | set(groups(v)) | {bundle + ".zip", "SHA256SUMS"}
    names = {p.name for p in folder.iterdir()}
    require(names == expected, f"Missing or unexpected artifacts: {sorted(names ^ expected)}")
    for path in folder.iterdir():
        require(path.is_file() and not path.is_symlink() and path.stat().st_size > 0, f"Bad asset: {path.name}")
    actual = {name: digest(folder / name) for name in names - {"SHA256SUMS"}}
    require(hashes((folder / "SHA256SUMS").read_text()) == actual, "SHA256SUMS mismatch")
    for name, group in groups(v).items():
        require(hashes((folder / name).read_text()) == {n: actual[n] for n in files if files[n] == group},
                f"{group} checksums mismatch")
    with zipfile.ZipFile(folder / (bundle + ".zip")) as z:
        prefix = bundle + "/"
        require(re.fullmatch("[0-9a-f]{40}", source) and z.read(prefix+"COMMIT").decode().strip() == source,
                "Unexpected bundle source commit")
        sums = hashes(z.read(prefix+"SHA256SUMS").decode())
        entries = [p for p in z.namelist() if not p.endswith("/")]
        require(len(entries) == len(sums)+1 and set(entries) == {prefix+n for n in sums} | {prefix+"SHA256SUMS"},
                "Unexpected bundle members")
        for n, sha in sums.items():
            require(".." not in Path(n).parts and not Path(n).is_absolute() and
                    hashlib.sha256(z.read(prefix+n)).hexdigest() == sha, f"Bad bundled file: {n}")
        for name, group in files.items():
            if group != "linux" or name.startswith("wakey-linux-"):
                require(sums.get(str(Path(group) / name)) == actual[name], f"Bundle mismatch: {name}")
    verify_platforms(folder, v, build)
    print(f"Verified {len(expected)} assets for {v} at {source}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--previous")
    parser.add_argument("--assemble", nargs=2, type=Path, metavar=("COLLECTED", "DEST"))
    args = parser.parse_args()
    if args.assemble:
        assemble(*args.assemble)
    else:
        print(*version(args.previous))
