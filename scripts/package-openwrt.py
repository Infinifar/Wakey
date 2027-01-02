"""Build a Wakey IPK in an isolated, checksum-pinned OpenWrt 24.10.4 SDK."""
import argparse
import hashlib
from pathlib import Path
import os
import shutil
import subprocess
import tarfile
import tempfile

ROOT = Path(__file__).resolve().parents[1]
SDKS = {
    "x86/64": "229e871f734a2cee5ce3ad6a3e98d3836b0899bfdeaea4d9c2c5cc7b1fce1407",
    "armsr/armv8": "321f4d4d61e02e54795fcb0ca25243955fc425ac7a71b0d86a83c7b16c5fc4ac",
    "mediatek/filogic": "b9762b8e1c8e114b0e6a252b98e94e6e4a1d2496beb9f6044c26227a8d78dee0",
    "rockchip/armv8": "bf2fd432f5573b4616fdf3c8afd04bb76c9ac6aa00af1f1f87120c207bdd64ce",
    "bcm27xx/bcm2711": "517cf1d2acad2ebe5e0ea9c24af50fefa7938a5c8928e6247e9f6d7be54a67a2",
    "bcm27xx/bcm2712": "6b66f394fe04636424553c18fb32a6246b8fea30d26ce41dc6004a24eec0878f",
}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("board", choices=SDKS)
    parser.add_argument("--cache", type=Path, default=ROOT / "target/sdk")
    parser.add_argument("--out", type=Path, default=ROOT / "target/ipk")
    args = parser.parse_args()
    board = args.board
    os.umask(0o022)
    name = f"openwrt-sdk-24.10.4-{board.replace('/', '-')}_gcc-13.3.0_musl.Linux-x86_64.tar.zst"
    args.cache.mkdir(parents=True, exist_ok=True)
    archive = (args.cache / name).resolve()
    if not archive.exists():
        url = f"https://downloads.openwrt.org/releases/24.10.4/targets/{board}/{name}"
        with tempfile.TemporaryDirectory(dir=args.cache) as pending:
            partial = Path(pending) / name
            subprocess.run(["curl", "--proto", "=https", "--proto-redir", "=https",
                            "-fsSL", "--retry", "2", "--connect-timeout", "15",
                            "--speed-limit", "1024", "--speed-time", "60", "--max-time", "480",
                            "-o", partial, url], check=True)
            with partial.open("rb") as stream:
                if hashlib.file_digest(stream, "sha256").hexdigest() != SDKS[board]:
                    raise RuntimeError(f"SDK checksum mismatch: {name}")
            partial.replace(archive)
    with archive.open("rb") as f:
        if hashlib.file_digest(f, "sha256").hexdigest() != SDKS[board]:
            raise RuntimeError(f"SDK checksum mismatch: {name}")
    cpu = "x86_64" if board == "x86/64" else "aarch64"
    target = f"{cpu}-unknown-linux-musl"
    env = dict(os.environ, **{f"CARGO_TARGET_{cpu.upper()}_UNKNOWN_LINUX_MUSL_LINKER": "rust-lld"})
    subprocess.run(["cargo", "build", "--release", "--locked", "-p", "wakey-bridge", "--target", target],
                   cwd=ROOT, env=env, check=True)
    binary = ROOT / env.get("CARGO_TARGET_DIR", "target") / target / "release/wakey-bridge"
    with tempfile.TemporaryDirectory(prefix="wakey-sdk-") as tmp:
        sdk = Path(tmp)
        subprocess.run(["tar", "--zstd", "-xf", archive, "--strip-components=1"], cwd=sdk, check=True)
        staging = sdk / "package/wakey"
        shutil.copytree(ROOT / "deploy/openwrt/wakey", staging)
        shutil.copy2(binary, staging / "files/wakey-bridge")
        for goal in ["defconfig", "package/wakey/compile"]:
            subprocess.run(["make", "-j2", "CONFIG_PACKAGE_wakey=m", goal], cwd=sdk, check=True)
        # SDKs place local packages in either the target feed or the base feed.
        packages = {p.resolve() for p in (sdk / "bin").rglob(f"wakey_*_{cpu}*.ipk")}
        if len(packages) != 1:
            raise RuntimeError(f"Expected one Wakey {cpu} IPK, found {len(packages)}")
        ipk = packages.pop()
        with tarfile.open(ipk) as pkg:
            with tarfile.open(fileobj=pkg.extractfile("./data.tar.gz")) as data:
                header = data.extractfile("./usr/bin/wakey-bridge").read(20)
                if header[:6] != b"\x7fELF\x02\x01" or int.from_bytes(header[18:20], "little") != (62 if cpu == "x86_64" else 183):
                    raise RuntimeError(f"Expected little-endian {cpu} ELF")
        args.out.mkdir(parents=True, exist_ok=True)
        print(shutil.copy2(ipk, args.out / ipk.name))


if __name__ == "__main__":
    main()
